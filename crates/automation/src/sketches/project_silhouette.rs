// SPDX-License-Identifier: GPL-2.0-only
//! Silhouette projection of solid and surface bodies (including ADR-0044 NURBS & Surfacing bodies)
//! onto 2D sketch planes for `sketch.projectSilhouette` (#4261).

use super::project::{encode_hex, project_3d_point};
use super::*;
use oblikovati_model::{
    sketch::SketchPlane,
    surfacing::mesh::{TriangleMesh, weld_duplicate_vertices},
    vec3::dot as dot3,
};
use std::collections::BTreeMap;

const SILHOUETTE_FACET_TOL: f64 = 0.02;
const MIN_SEG_LEN_2D: f64 = 1e-5; // tol:geom minimum projected 2D silhouette segment length in cm
const NORMAL_EPS: f64 = 1e-7; // tol:numeric horizon normal-dot straddle band
const WELD_VERTEX_TOL_CM: f64 = 1e-6; // tol:mesh vertex weld tolerance for silhouette horizon detection
const COLLINEAR_CROSS_EPS: f64 = 1e-4; // tol:geom collinearity sine threshold for 2D silhouette merge

type Segment2D = ([f64; 2], [f64; 2]);

/// Project silhouette/horizon (and optional open-boundary) edges of solid or surface bodies
/// relative to the sketch plane normal into 2D projected sketch geometry.
pub(crate) fn project_silhouette_with_owner<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &mut FileWorkspace<O, W, F>,
    owner: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    request: ProjectSilhouetteArgs,
) -> Result<Vec<u8>, Error> {
    let (document, sketch) = active_sketch(files, request.sketch_index)?;
    let prox = request.proximity_point.as_deref().ok_or_else(|| {
        Error("sketch.projectSilhouette: proximityPoint must be [x, y, z]".into())
    })?;
    if prox.len() != 3 || !prox.iter().all(|v| v.is_finite()) {
        return Err(Error(format!(
            "sketch.projectSilhouette: proximityPoint must be 3 finite numbers, got {}",
            prox.len()
        )));
    }
    let Some(owner) = owner else {
        return Err(Error(format!(
            "sketch.projectSilhouette: face {:?} has no silhouette on the sketch plane",
            request.face_ref
        )));
    };
    owner.ensure_part(files, document).map_err(Error)?;

    let (plane, segments_2d) = collect_silhouette_segments(
        files,
        owner,
        document,
        sketch,
        &request.face_ref,
        request.include_boundary,
    )?;
    if segments_2d.is_empty() {
        return Err(Error(format!(
            "sketch.projectSilhouette: face {:?} has no silhouette on the sketch plane",
            request.face_ref
        )));
    }
    let _ = plane;
    let merged = simplify_collinear_segments(segments_2d);

    files
        .commands(document)
        .map_err(api_error)?
        .run_projected(
            "Project Silhouette",
            |snapshot, ids| {
                let mut geometry = snapshot
                    .sketches
                    .get(sketch)
                    .map_err(api_error)?
                    .geometry()
                    .clone();
                let mut created = Vec::with_capacity(merged.len());
                for (a, b) in &merged {
                    let p0 = ids.allocate_sketch_entity().map_err(api_error)?;
                    let p1 = ids.allocate_sketch_entity().map_err(api_error)?;
                    let line = ids.allocate_sketch_entity().map_err(api_error)?;
                    geometry.add_point(p0, *a).map_err(api_error)?;
                    geometry.add_point(p1, *b).map_err(api_error)?;
                    geometry.add_line(line, [p0, p1]).map_err(api_error)?;
                    let _ = geometry.set_curve_construction(&[line], true);
                    created.push(line.0);
                }
                if !created.is_empty() {
                    snapshot
                        .sketches
                        .replace_geometry(sketch, geometry)
                        .map_err(api_error)?;
                }
                Ok(created)
            },
            |_, created| {
                encode(&ProjectGeometryResult {
                    created: Some(created),
                    healthy: true,
                })
            },
        )
        .map_err(api_error)
}

type SketchPlanePartContext<'a, O> = (
    &'a oblikovati_session::DocumentSession<O>,
    oblikovati_model::identity::DocumentGuid,
    &'a oblikovati_model::feature::part::PartFeatureEvaluation<
        oblikovati_martensite::NamedSolid,
        oblikovati_martensite::EvaluationFailure,
    >,
    SketchPlane,
);

pub(super) fn resolve_sketch_plane_and_part<'a, O, W, F>(
    files: &'a FileWorkspace<O, W, F>,
    owner: &'a dyn crate::PartUpdateAccess<O, W, F>,
    document: u64,
    sketch: DocumentSketchId,
) -> Result<SketchPlanePartContext<'a, O>, Error>
where
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
{
    let workspace = files.workspace();
    let session = workspace.session(document).map_err(api_error)?;
    let guid = workspace
        .identity(document)
        .map_err(api_error)?
        .internal_name;
    let evaluation = owner.current_part(files, document).map_err(Error)?;
    let datums = evaluation.datum_evaluation();
    let plane = session
        .snapshot()
        .resolve_sketch_plane_with_datums(sketch, &datums)
        .or_else(|_| session.snapshot().resolve_sketch_plane(sketch))
        .map_err(api_error)?;
    Ok((session, guid, evaluation, plane))
}

fn collect_silhouette_segments<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    owner: &dyn crate::PartUpdateAccess<O, W, F>,
    document: u64,
    sketch: DocumentSketchId,
    face_ref: &str,
    include_boundary: bool,
) -> Result<(SketchPlane, Vec<Segment2D>), Error> {
    let (session, guid, evaluation, plane) =
        resolve_sketch_plane_and_part(files, owner, document, sketch)?;
    let view_dir = plane.normal();

    let trimmed_ref = face_ref.trim();
    let face_index_target = trimmed_ref
        .strip_prefix("face/")
        .and_then(|s| s.parse::<usize>().ok());
    let body_index_target = trimmed_ref
        .strip_prefix("body/")
        .and_then(|s| s.parse::<usize>().ok());

    let mut facet_sets: Vec<(FacetSetResult, bool)> = Vec::new();
    let mut visible_body_idx = 0usize;
    let mut global_face_idx = 0usize;

    for (feature_id, body) in evaluation.ordered_body_outputs() {
        let Ok(raw_key) = body.body_reference_key(session.history(), guid) else {
            continue;
        };
        let body_key = encode_hex(raw_key);
        if !session.body_visible(&body_key) {
            continue;
        }
        let is_surface = body.is_surface();
        let feat_name = session
            .snapshot()
            .work_geometry
            .features()
            .iter()
            .find(|f| f.id() == feature_id)
            .map(|f| f.name());
        let cur_body_idx = visible_body_idx;
        visible_body_idx += 1;

        if trimmed_ref.is_empty()
            || trimmed_ref == "all"
            || body_key == trimmed_ref
            || feat_name == Some(trimmed_ref)
        {
            if let Ok(facets) =
                body.body_calculate_facets(session.history(), guid, SILHOUETTE_FACET_TOL, false)
            {
                facet_sets.push((facets, is_surface));
            }
            continue;
        }
        if let Some(target_b) = body_index_target {
            if cur_body_idx == target_b
                && let Ok(facets) =
                    body.body_calculate_facets(session.history(), guid, SILHOUETTE_FACET_TOL, false)
            {
                facet_sets.push((facets, is_surface));
                break;
            }
            continue;
        }
        if let Some(target_f) = face_index_target {
            if let Ok(keys) = body.face_reference_keys(session.history(), guid) {
                if target_f >= global_face_idx && target_f < global_face_idx + keys.len() {
                    let key_hex = encode_hex(&keys[target_f - global_face_idx]);
                    if let Ok(facets) = body.face_calculate_facets(
                        session.history(),
                        guid,
                        &key_hex,
                        SILHOUETTE_FACET_TOL,
                    ) {
                        facet_sets.push((facets, is_surface));
                    }
                    break;
                }
                global_face_idx += keys.len();
            }
            continue;
        }
        if let Ok(facets) =
            body.face_calculate_facets(session.history(), guid, trimmed_ref, SILHOUETTE_FACET_TOL)
        {
            facet_sets.push((facets, is_surface));
            break;
        }
    }

    let mut segments_2d = Vec::new();
    for (facets, is_surface) in &facet_sets {
        let before = segments_2d.len();
        extract_silhouette_from_facets(facets, plane, view_dir, include_boundary, &mut segments_2d);
        if *is_surface && !include_boundary && segments_2d.len() == before {
            extract_silhouette_from_facets(facets, plane, view_dir, true, &mut segments_2d);
        }
    }
    dedup_segments_2d(&mut segments_2d);
    Ok((plane, segments_2d))
}

fn extract_silhouette_from_facets(
    facets: &FacetSetResult,
    plane: SketchPlane,
    view_dir: [f64; 3],
    include_boundary: bool,
    out: &mut Vec<([f64; 2], [f64; 2])>,
) {
    let (Some(coords), Some(indices)) = (
        facets.vertex_coordinates.as_deref(),
        facets.vertex_indices.as_deref(),
    ) else {
        return;
    };
    let vertices: Vec<[f64; 3]> = coords.as_chunks::<3>().0.to_vec();
    let triangles: Vec<[usize; 3]> = indices
        .as_chunks::<3>()
        .0
        .iter()
        .filter_map(|&[t0, t1, t2]| {
            let (a, b, c) = (
                usize::try_from(t0).ok()?,
                usize::try_from(t1).ok()?,
                usize::try_from(t2).ok()?,
            );
            (a < vertices.len() && b < vertices.len() && c < vertices.len()).then_some([a, b, c])
        })
        .collect();
    let Ok(raw_mesh) = TriangleMesh::new(vertices, triangles) else {
        return;
    };
    let Ok(mesh) = weld_duplicate_vertices(&raw_mesh, WELD_VERTEX_TOL_CM) else {
        return;
    };
    let tri_normals = mesh.face_normals();
    let tri_dots: Vec<f64> = tri_normals.iter().map(|&n| dot3(n, view_dir)).collect();

    let mut edge_tris: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for (ti, &[a, b, c]) in mesh.triangles.iter().enumerate() {
        for (u, v) in [(a, b), (b, c), (c, a)] {
            let key = if u <= v { (u, v) } else { (v, u) };
            edge_tris.entry(key).or_default().push(ti);
        }
    }

    for ((u, v), tris) in edge_tris {
        let is_boundary = tris.len() == 1;
        let is_horizon = tris.len() >= 2 && normals_straddle_view(&tris, &tri_dots);
        if is_horizon || (include_boundary && is_boundary) {
            let a2 = project_3d_point(plane, mesh.vertices[u]);
            let b2 = project_3d_point(plane, mesh.vertices[v]);
            if (b2[0] - a2[0]).hypot(b2[1] - a2[1]) >= MIN_SEG_LEN_2D {
                out.push((a2, b2));
            }
        }
    }
}

fn normals_straddle_view(tris: &[usize], tri_dots: &[f64]) -> bool {
    let mut has_pos = false;
    let mut has_neg = false;
    let mut has_zero = false;
    for &ti in tris {
        let d = tri_dots[ti];
        if d > NORMAL_EPS {
            has_pos = true;
        } else if d < -NORMAL_EPS {
            has_neg = true;
        } else {
            has_zero = true;
        }
    }
    (has_pos && has_neg) || (has_zero && (has_pos || has_neg))
}

fn dedup_segments_2d(segs: &mut Vec<([f64; 2], [f64; 2])>) {
    let mut unique: Vec<([f64; 2], [f64; 2])> = Vec::with_capacity(segs.len());
    for &(a, b) in segs.iter() {
        let dup = unique.iter().any(|&(ua, ub)| {
            (dist2(a, ua) < MIN_SEG_LEN_2D && dist2(b, ub) < MIN_SEG_LEN_2D)
                || (dist2(a, ub) < MIN_SEG_LEN_2D && dist2(b, ua) < MIN_SEG_LEN_2D)
        });
        if !dup {
            unique.push((a, b));
        }
    }
    *segs = unique;
}

fn simplify_collinear_segments(segs: Vec<([f64; 2], [f64; 2])>) -> Vec<([f64; 2], [f64; 2])> {
    let mut out = segs;
    let mut changed = true;
    while changed {
        changed = false;
        'outer: for i in 0..out.len() {
            for j in (i + 1)..out.len() {
                if let Some(merged) = try_merge_collinear(out[i], out[j]) {
                    out[i] = merged;
                    out.remove(j);
                    changed = true;
                    break 'outer;
                }
            }
        }
    }
    out
}

fn try_merge_collinear(
    s1: ([f64; 2], [f64; 2]),
    s2: ([f64; 2], [f64; 2]),
) -> Option<([f64; 2], [f64; 2])> {
    let (a, b) = s1;
    let (c, d) = s2;
    let (p0, shared, p1) = if dist2(b, c) < MIN_SEG_LEN_2D {
        (a, b, d)
    } else if dist2(b, d) < MIN_SEG_LEN_2D {
        (a, b, c)
    } else if dist2(a, c) < MIN_SEG_LEN_2D {
        (b, a, d)
    } else if dist2(a, d) < MIN_SEG_LEN_2D {
        (b, a, c)
    } else {
        return None;
    };
    let u = [shared[0] - p0[0], shared[1] - p0[1]];
    let v = [p1[0] - shared[0], p1[1] - shared[1]];
    let lu = u[0].hypot(u[1]);
    let lv = v[0].hypot(v[1]);
    if lu < MIN_SEG_LEN_2D || lv < MIN_SEG_LEN_2D {
        return None;
    }
    let cross = (u[0] * v[1] - u[1] * v[0]).abs() / (lu * lv);
    let dot = (u[0] * v[0] + u[1] * v[1]) / (lu * lv);
    if cross < COLLINEAR_CROSS_EPS && dot > 0.999 {
        Some((p0, p1))
    } else {
        None
    }
}

fn dist2(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
