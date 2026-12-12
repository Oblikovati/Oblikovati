// SPDX-License-Identifier: GPL-2.0-only
//! Silhouette projection of solid and surface bodies (including ADR-0044 NURBS & Surfacing bodies)
//! onto 2D sketch planes for `sketch.projectSilhouette` (#4261).

use super::project::{encode_hex, project_3d_point};
use super::*;
use oblikovati_model::{
    feature::{FeatureId, part::PartFeatureEvaluation},
    identity::DocumentGuid,
    sketch::{SketchEntityId, SketchPlane},
    surfacing::mesh::{TriangleMesh, weld_duplicate_vertices},
    vec3::dot as dot3,
};
use std::collections::BTreeMap;

const SILHOUETTE_FACET_TOL: f64 = 0.02; // tol:tessellation silhouette facet chord tolerance in cm
const MIN_SEG_LEN_2D: f64 = 1e-5; // tol:geom minimum projected 2D silhouette segment length in cm
const NORMAL_EPS: f64 = 1e-7; // tol:numeric horizon normal-dot straddle band
const WELD_VERTEX_TOL_CM: f64 = 1e-6; // tol:mesh vertex weld tolerance for silhouette horizon detection
const COLLINEAR_CROSS_EPS: f64 = 1e-4; // tol:geom collinearity sine threshold for 2D silhouette merge

type Segment2D = ([f64; 2], [f64; 2]);
type PartEval = PartFeatureEvaluation<
    oblikovati_martensite::NamedSolid,
    oblikovati_martensite::EvaluationFailure,
>;
type SketchPlanePartContext<'a, O> = (
    &'a oblikovati_session::DocumentSession<O>,
    DocumentGuid,
    &'a PartEval,
    SketchPlane,
);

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
    validate_proximity_point(request.proximity_point.as_deref())?;
    let owner = owner.ok_or_else(|| no_silhouette_err(&request.face_ref))?;
    owner.ensure_part(files, document).map_err(Error)?;
    let segments_2d = collect_silhouette_segments(
        files,
        owner,
        document,
        sketch,
        &request.face_ref,
        request.include_boundary,
    )?;
    if segments_2d.is_empty() {
        return Err(no_silhouette_err(&request.face_ref));
    }
    let merged = simplify_collinear_segments(segments_2d);
    commit_silhouette_lines(files, document, sketch, &merged)
}

fn no_silhouette_err(face_ref: &str) -> Error {
    Error(format!(
        "sketch.projectSilhouette: face {face_ref:?} has no silhouette on the sketch plane"
    ))
}

fn validate_proximity_point(prox: Option<&[f64]>) -> Result<(), Error> {
    let prox = prox.ok_or_else(|| {
        Error("sketch.projectSilhouette: proximityPoint must be [x, y, z]".into())
    })?;
    if prox.len() != 3 || !prox.iter().all(|v| v.is_finite()) {
        return Err(Error(format!(
            "sketch.projectSilhouette: proximityPoint must be 3 finite numbers, got {}",
            prox.len()
        )));
    }
    Ok(())
}

fn commit_silhouette_lines<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    document: u64,
    sketch: DocumentSketchId,
    merged: &[Segment2D],
) -> Result<Vec<u8>, Error> {
    files
        .commands(document)
        .map_err(api_error)?
        .run_projected(
            "Project Silhouette",
            |snapshot, ids| append_construction_segments(snapshot, ids, sketch, merged),
            |_, created| {
                encode(&ProjectGeometryResult {
                    created: Some(created),
                    healthy: true,
                })
            },
        )
        .map_err(api_error)
}

fn append_construction_segments(
    snapshot: &mut oblikovati_model::history::DocumentSnapshot,
    ids: &mut oblikovati_model::history::RecipeReservations<'_>,
    sketch: DocumentSketchId,
    merged: &[Segment2D],
) -> Result<Vec<u64>, Error> {
    let mut geometry = snapshot
        .sketches
        .get(sketch)
        .map_err(api_error)?
        .geometry()
        .clone();
    let mut created = Vec::with_capacity(merged.len());
    for &(a, b) in merged {
        let (p0, p1, line) = allocate_segment_ids(ids)?;
        geometry.add_point(p0, a).map_err(api_error)?;
        geometry.add_point(p1, b).map_err(api_error)?;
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
}

fn allocate_segment_ids(
    ids: &mut oblikovati_model::history::RecipeReservations<'_>,
) -> Result<(SketchEntityId, SketchEntityId, SketchEntityId), Error> {
    Ok((
        ids.allocate_sketch_entity().map_err(api_error)?,
        ids.allocate_sketch_entity().map_err(api_error)?,
        ids.allocate_sketch_entity().map_err(api_error)?,
    ))
}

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

enum SilhouetteTarget<'a> {
    All,
    BodyIndex(usize),
    FaceIndex(usize),
    Named(&'a str),
}

fn parse_silhouette_target(raw: &str) -> SilhouetteTarget<'_> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "all" {
        return SilhouetteTarget::All;
    }
    if let Some(idx) = trimmed.strip_prefix("body/").and_then(|s| s.parse().ok()) {
        return SilhouetteTarget::BodyIndex(idx);
    }
    if let Some(idx) = trimmed.strip_prefix("face/").and_then(|s| s.parse().ok()) {
        return SilhouetteTarget::FaceIndex(idx);
    }
    SilhouetteTarget::Named(trimmed)
}

fn collect_silhouette_segments<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    owner: &dyn crate::PartUpdateAccess<O, W, F>,
    document: u64,
    sketch: DocumentSketchId,
    face_ref: &str,
    include_boundary: bool,
) -> Result<Vec<Segment2D>, Error> {
    let (session, guid, evaluation, plane) =
        resolve_sketch_plane_and_part(files, owner, document, sketch)?;
    let target = parse_silhouette_target(face_ref);
    let facet_sets = SilhouetteCollector::new(session, guid).collect(evaluation, target);
    let mut segments_2d = extract_facet_segments(&facet_sets, plane, include_boundary);
    dedup_segments_2d(&mut segments_2d);
    Ok(segments_2d)
}

struct SilhouetteCollector<'a, O: TransactionObserver> {
    session: &'a oblikovati_session::DocumentSession<O>,
    guid: DocumentGuid,
    visible_body_idx: usize,
    global_face_idx: usize,
    facet_sets: Vec<(FacetSetResult, bool)>,
}

impl<'a, O: TransactionObserver> SilhouetteCollector<'a, O> {
    fn new(session: &'a oblikovati_session::DocumentSession<O>, guid: DocumentGuid) -> Self {
        Self {
            session,
            guid,
            visible_body_idx: 0,
            global_face_idx: 0,
            facet_sets: Vec::new(),
        }
    }

    fn collect(
        mut self,
        evaluation: &PartEval,
        target: SilhouetteTarget<'_>,
    ) -> Vec<(FacetSetResult, bool)> {
        for (feature_id, body) in evaluation.ordered_body_outputs() {
            let Some(body_key) = visible_body_key(self.session, self.guid, body) else {
                continue;
            };
            if self.append_body(feature_id, body, &body_key, &target) {
                break;
            }
        }
        self.facet_sets
    }

    fn append_body(
        &mut self,
        feature_id: FeatureId,
        body: &oblikovati_martensite::NamedSolid,
        body_key: &str,
        target: &SilhouetteTarget<'_>,
    ) -> bool {
        let cur_idx = self.visible_body_idx;
        self.visible_body_idx += 1;
        match target {
            SilhouetteTarget::All => {
                self.push_whole_body(body);
                false
            }
            SilhouetteTarget::BodyIndex(want) => cur_idx == *want && self.push_whole_body(body),
            SilhouetteTarget::FaceIndex(want) => self.push_indexed_face(body, *want),
            SilhouetteTarget::Named(name) => self.push_named(feature_id, body, body_key, name),
        }
    }

    fn push_whole_body(&mut self, body: &oblikovati_martensite::NamedSolid) -> bool {
        let h = self.session.history();
        if let Ok(facets) = body.body_calculate_facets(h, self.guid, SILHOUETTE_FACET_TOL, false) {
            self.facet_sets.push((facets, body.is_surface()));
        }
        true
    }

    fn push_indexed_face(
        &mut self,
        body: &oblikovati_martensite::NamedSolid,
        target_f: usize,
    ) -> bool {
        let h = self.session.history();
        let Ok(keys) = body.face_reference_keys(h, self.guid) else {
            return false;
        };
        let end = self.global_face_idx + keys.len();
        if target_f < self.global_face_idx || target_f >= end {
            self.global_face_idx = end;
            return false;
        }
        let key_hex = encode_hex(&keys[target_f - self.global_face_idx]);
        if let Ok(facets) = body.face_calculate_facets(h, self.guid, &key_hex, SILHOUETTE_FACET_TOL)
        {
            self.facet_sets.push((facets, body.is_surface()));
        }
        true
    }

    fn push_named(
        &mut self,
        feature_id: FeatureId,
        body: &oblikovati_martensite::NamedSolid,
        body_key: &str,
        name: &str,
    ) -> bool {
        if body_key == name || self.feature_name(feature_id) == Some(name) {
            self.push_whole_body(body);
            return false;
        }
        let h = self.session.history();
        if let Ok(facets) = body.face_calculate_facets(h, self.guid, name, SILHOUETTE_FACET_TOL) {
            self.facet_sets.push((facets, body.is_surface()));
            return true;
        }
        false
    }

    fn feature_name(&self, feature_id: FeatureId) -> Option<&str> {
        self.session
            .snapshot()
            .work_geometry
            .features()
            .iter()
            .find(|f| f.id() == feature_id)
            .map(|f| f.name())
    }
}

fn visible_body_key<O: TransactionObserver>(
    session: &oblikovati_session::DocumentSession<O>,
    guid: DocumentGuid,
    body: &oblikovati_martensite::NamedSolid,
) -> Option<String> {
    let raw_key = body.body_reference_key(session.history(), guid).ok()?;
    let body_key = encode_hex(raw_key);
    session.body_visible(&body_key).then_some(body_key)
}

fn extract_facet_segments(
    facet_sets: &[(FacetSetResult, bool)],
    plane: SketchPlane,
    include_boundary: bool,
) -> Vec<Segment2D> {
    let view_dir = plane.normal();
    let mut segments_2d = Vec::new();
    for (facets, is_surface) in facet_sets {
        let before = segments_2d.len();
        extract_silhouette_from_facets(facets, plane, view_dir, include_boundary, &mut segments_2d);
        if *is_surface && !include_boundary && segments_2d.len() == before {
            extract_silhouette_from_facets(facets, plane, view_dir, true, &mut segments_2d);
        }
    }
    segments_2d
}

fn extract_silhouette_from_facets(
    facets: &FacetSetResult,
    plane: SketchPlane,
    view_dir: [f64; 3],
    include_boundary: bool,
    out: &mut Vec<Segment2D>,
) {
    let Some(mesh) = build_welded_mesh(facets) else {
        return;
    };
    let dots: Vec<f64> = mesh
        .face_normals()
        .iter()
        .map(|&n| dot3(n, view_dir))
        .collect();
    for ((u, v), tris) in build_edge_triangles(&mesh) {
        let keep = (tris.len() >= 2 && normals_straddle_view(&tris, &dots))
            || (include_boundary && tris.len() == 1);
        if keep {
            push_projected_segment(plane, mesh.vertices[u], mesh.vertices[v], out);
        }
    }
}

fn build_welded_mesh(facets: &FacetSetResult) -> Option<TriangleMesh> {
    let coords = facets.vertex_coordinates.as_deref()?;
    let indices = facets.vertex_indices.as_deref()?;
    let vertices: Vec<[f64; 3]> = coords.as_chunks::<3>().0.to_vec();
    let raw = TriangleMesh::new(vertices, valid_triangles(indices, coords.len() / 3)).ok()?;
    weld_duplicate_vertices(&raw, WELD_VERTEX_TOL_CM).ok()
}

fn valid_triangles(indices: &[i64], vertex_count: usize) -> Vec<[usize; 3]> {
    indices
        .as_chunks::<3>()
        .0
        .iter()
        .filter_map(|&[t0, t1, t2]| {
            let tri = [
                usize::try_from(t0).ok()?,
                usize::try_from(t1).ok()?,
                usize::try_from(t2).ok()?,
            ];
            tri.into_iter().all(|i| i < vertex_count).then_some(tri)
        })
        .collect()
}

fn build_edge_triangles(mesh: &TriangleMesh) -> BTreeMap<(usize, usize), Vec<usize>> {
    let mut edges: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for (ti, &[a, b, c]) in mesh.triangles.iter().enumerate() {
        for (u, v) in [(a, b), (b, c), (c, a)] {
            edges.entry((u.min(v), u.max(v))).or_default().push(ti);
        }
    }
    edges
}

fn push_projected_segment(
    plane: SketchPlane,
    a3: [f64; 3],
    b3: [f64; 3],
    out: &mut Vec<Segment2D>,
) {
    let (a2, b2) = (project_3d_point(plane, a3), project_3d_point(plane, b3));
    if dist2(a2, b2) >= MIN_SEG_LEN_2D {
        out.push((a2, b2));
    }
}

fn normals_straddle_view(tris: &[usize], dots: &[f64]) -> bool {
    let (mut pos, mut neg, mut zero) = (false, false, false);
    for &ti in tris {
        pos |= dots[ti] > NORMAL_EPS;
        neg |= dots[ti] < -NORMAL_EPS;
        zero |= dots[ti].abs() <= NORMAL_EPS;
    }
    (pos && neg) || (zero && (pos || neg))
}

fn dedup_segments_2d(segs: &mut Vec<Segment2D>) {
    let mut unique: Vec<Segment2D> = Vec::with_capacity(segs.len());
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

fn simplify_collinear_segments(mut out: Vec<Segment2D>) -> Vec<Segment2D> {
    while merge_first_collinear_pair(&mut out) {}
    out
}

fn merge_first_collinear_pair(out: &mut Vec<Segment2D>) -> bool {
    for i in 0..out.len() {
        if let Some((j, merged)) =
            ((i + 1)..out.len()).find_map(|j| try_merge_collinear(out[i], out[j]).map(|m| (j, m)))
        {
            out[i] = merged;
            out.remove(j);
            return true;
        }
    }
    false
}

fn try_merge_collinear(s1: Segment2D, s2: Segment2D) -> Option<Segment2D> {
    let (p0, shared, p1) = shared_endpoint_order(s1, s2)?;
    let (u, v) = (
        [shared[0] - p0[0], shared[1] - p0[1]],
        [p1[0] - shared[0], p1[1] - shared[1]],
    );
    let (lu, lv) = (u[0].hypot(u[1]), v[0].hypot(v[1]));
    if lu < MIN_SEG_LEN_2D || lv < MIN_SEG_LEN_2D {
        return None;
    }
    let cross = (u[0] * v[1] - u[1] * v[0]).abs() / (lu * lv);
    let dot = (u[0] * v[0] + u[1] * v[1]) / (lu * lv);
    (cross < COLLINEAR_CROSS_EPS && dot > 0.999).then_some((p0, p1))
}

fn shared_endpoint_order(
    (a, b): Segment2D,
    (c, d): Segment2D,
) -> Option<([f64; 2], [f64; 2], [f64; 2])> {
    [
        (dist2(b, c), (a, b, d)),
        (dist2(b, d), (a, b, c)),
        (dist2(a, c), (b, a, d)),
        (dist2(a, d), (b, a, c)),
    ]
    .into_iter()
    .find(|(d, _)| *d < MIN_SEG_LEN_2D)
    .map(|(_, order)| order)
}

fn dist2(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
