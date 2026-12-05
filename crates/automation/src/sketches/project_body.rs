// SPDX-License-Identifier: GPL-2.0-only
//! Project 3D model edges, surface body boundaries, faces, and curves-on-surface (COS) onto
//! an active 2D sketch plane for `sketch.project` (`project_with_owner`, #4248, #4261).

use super::project::{encode_hex, project_3d_point};
use super::*;
use oblikovati_model::{
    feature::surfacing_feature::{
        SurfacingGeometryRef, resolve_curve_ref, resolve_surface_body_ref,
    },
    sketch::SketchPlane,
};

const EDGE_DEFLECTION: f64 = 0.02;
const MIN_PT_DIST_2D: f64 = 1e-5;
const STRAIGHT_CHORD_TOL: f64 = 1e-4;

/// 2D curve projected from a 3D body edge, face boundary, or curve-on-surface.
pub(super) enum ProjectedCurve2D {
    Segment([f64; 2], [f64; 2]),
    Spline(Vec<[f64; 2]>),
}

/// Resolve a non-origin `sketch.project` reference string against the evaluated Part bodies and
/// surfacing features, returning projected 2D segments/splines on `plane`.
pub(super) fn resolve_body_projection_curves<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &FileWorkspace<O, W, F>,
    owner: Option<&dyn crate::PartUpdateAccess<O, W, F>>,
    document: u64,
    plane: SketchPlane,
    reference: &str,
) -> Result<Vec<ProjectedCurve2D>, Error> {
    let trimmed = reference.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    let workspace = files.workspace();
    let session = workspace.session(document).map_err(api_error)?;
    let snapshot = session.snapshot();

    // 1. Try evaluated Martensite bodies (exact edge keys, edge/N, face/N, body/N, or feature name).
    if let Some(owner) = owner
        && let Ok(evaluation) = owner.current_part(files, document)
        && let Ok(identity) = workspace.identity(document)
    {
        let guid = identity.internal_name;
        let polylines = collect_evaluated_edge_polylines(
            snapshot,
            session.history(),
            guid,
            evaluation,
            trimmed,
        );
        if !polylines.is_empty() {
            return Ok(polylines_to_projected_2d(plane, &polylines));
        }
    }

    // 2. Fall back to direct surfacing/model curve or surface boundary resolution from snapshot.
    let polylines = resolve_snapshot_feature_polylines(snapshot, trimmed);
    Ok(polylines_to_projected_2d(plane, &polylines))
}

fn collect_evaluated_edge_polylines<E>(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    history: &oblikovati_model::history::DocumentEditHistory,
    guid: oblikovati_model::identity::DocumentGuid,
    evaluation: &oblikovati_model::feature::part::PartFeatureEvaluation<
        oblikovati_martensite::NamedSolid,
        E,
    >,
    reference: &str,
) -> Vec<Vec<[f64; 3]>> {
    let edge_index_target = reference
        .strip_prefix("edge/")
        .and_then(|s| s.parse::<usize>().ok());
    let body_index_target = reference
        .strip_prefix("body/")
        .and_then(|s| s.parse::<usize>().ok());
    let face_index_target = reference
        .strip_prefix("face/")
        .and_then(|s| s.parse::<usize>().ok());

    let (feat_name_filter, feat_edge_idx) = match parse_feature_edge_ref(reference) {
        Some((name, idx)) => (Some(name), idx),
        None => (None, None),
    };

    let mut out = Vec::new();
    let mut global_edge = 0usize;
    let mut global_face = 0usize;

    for (body_idx, (feature_id, body)) in evaluation.ordered_body_outputs().enumerate() {
        let feat_name = snapshot
            .work_geometry
            .features()
            .iter()
            .find(|f| f.id() == feature_id)
            .map(|f| f.name());
        let Ok(edge_keys) = body.edge_reference_keys(history, guid) else {
            continue;
        };
        let body_key = body
            .body_reference_key(history, guid)
            .map(encode_hex)
            .unwrap_or_default();

        // Direct hex edge key match
        for key in &edge_keys {
            if encode_hex(key) == reference {
                push_edge_polyline(body, history, guid, key, &mut out);
                return out;
            }
        }
        // Global edge/N
        if let Some(target_e) = edge_index_target {
            if target_e >= global_edge && target_e < global_edge + edge_keys.len() {
                push_edge_polyline(
                    body,
                    history,
                    guid,
                    &edge_keys[target_e - global_edge],
                    &mut out,
                );
                return out;
            }
            global_edge += edge_keys.len();
            continue;
        }
        // Global body/N or hex body key
        if body_index_target == Some(body_idx) || (!body_key.is_empty() && body_key == reference) {
            for key in &edge_keys {
                push_edge_polyline(body, history, guid, key, &mut out);
            }
            return out;
        }
        // Global face/N or hex face key
        if let Ok(face_keys) = body.face_reference_keys(history, guid) {
            let face_match = face_index_target
                .is_some_and(|tf| tf >= global_face && tf < global_face + face_keys.len())
                || face_keys.iter().any(|fk| encode_hex(fk) == reference);
            if face_match {
                for key in &edge_keys {
                    push_edge_polyline(body, history, guid, key, &mut out);
                }
                return out;
            }
            global_face += face_keys.len();
        }
        // Feature name match (e.g. "Skin1", "Skin1:edge/0", "surface:Skin1", "edge:Skin1:0")
        if let Some(target_name) = feat_name_filter
            && feat_name == Some(target_name)
        {
            if let Some(local_edge) = feat_edge_idx {
                if let Some(key) = edge_keys.get(local_edge) {
                    push_edge_polyline(body, history, guid, key, &mut out);
                }
            } else {
                for key in &edge_keys {
                    push_edge_polyline(body, history, guid, key, &mut out);
                }
            }
            return out;
        }
    }
    out
}

fn push_edge_polyline(
    body: &oblikovati_martensite::NamedSolid,
    history: &oblikovati_model::history::DocumentEditHistory,
    guid: oblikovati_model::identity::DocumentGuid,
    key: &[u8],
    out: &mut Vec<Vec<[f64; 3]>>,
) {
    let Ok(segs) = body.edge_display_segments(history, guid, key, EDGE_DEFLECTION) else {
        return;
    };
    if segs.is_empty() {
        return;
    }
    let mut pts = Vec::with_capacity(segs.len() + 1);
    pts.push(segs[0][0]);
    for seg in segs {
        pts.push(seg[1]);
    }
    out.push(pts);
}

fn resolve_snapshot_feature_polylines(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    reference: &str,
) -> Vec<Vec<[f64; 3]>> {
    let Some((feature_name, edge_idx)) = parse_feature_edge_ref(reference) else {
        return Vec::new();
    };
    if let Some(idx) = edge_idx {
        let r = SurfacingGeometryRef::model_edge(feature_name, idx);
        if let Ok(curve) = resolve_curve_ref(snapshot, &r) {
            return vec![sample_nurbs_curve(&curve, 12)];
        }
    }
    if let Ok(curve) = resolve_curve_ref(snapshot, &SurfacingGeometryRef::model_edge(feature_name, 0))
        && snapshot.work_geometry.features().iter().any(|f| {
            f.name() == feature_name
                && matches!(
                    f.definition(),
                    oblikovati_model::feature::part::PartFeatureDefinition::Surfacing(def)
                        if matches!(
                            def.operation(),
                            oblikovati_model::feature::surfacing_feature::SurfacingOperation::Curve3D { .. }
                        )
                )
        })
    {
        return vec![sample_nurbs_curve(&curve, 12)];
    }
    let r = SurfacingGeometryRef::surface_body(feature_name, 0);
    if let Ok((patch, _)) = resolve_surface_body_ref(snapshot, &r) {
        let (u0, u1) = patch.u_domain();
        let (v0, v1) = patch.v_domain();
        let mut out = Vec::with_capacity(4);
        let n = 12usize;
        out.push(
            (0..=n)
                .map(|i| patch.eval(u0 + (u1 - u0) * (i as f64 / n as f64), v0))
                .collect(),
        );
        out.push(
            (0..=n)
                .map(|i| patch.eval(u1, v0 + (v1 - v0) * (i as f64 / n as f64)))
                .collect(),
        );
        out.push(
            (0..=n)
                .map(|i| patch.eval(u0 + (u1 - u0) * (i as f64 / n as f64), v1))
                .collect(),
        );
        out.push(
            (0..=n)
                .map(|i| patch.eval(u0, v0 + (v1 - v0) * (i as f64 / n as f64)))
                .collect(),
        );
        return out;
    }
    Vec::new()
}

fn parse_feature_edge_ref(reference: &str) -> Option<(&str, Option<usize>)> {
    if let Some(rest) = reference.strip_prefix("edge:") {
        if let Some((name, idx_str)) = rest.rsplit_once(':')
            && let Ok(idx) = idx_str.parse::<usize>()
        {
            return Some((name, Some(idx)));
        }
        return Some((rest, Some(0)));
    }
    if let Some(rest) = reference
        .strip_prefix("surface:")
        .or_else(|| reference.strip_prefix("curve:"))
        .or_else(|| reference.strip_prefix("body:"))
    {
        return Some((rest, None));
    }
    if let Some((name, edge_part)) = reference.split_once(":edge/")
        && let Ok(idx) = edge_part.parse::<usize>()
    {
        return Some((name, Some(idx)));
    }
    if !reference.contains('/') {
        return Some((reference, None));
    }
    None
}

fn sample_nurbs_curve(
    curve: &oblikovati_model::surfacing::NurbsCurve3D,
    samples: usize,
) -> Vec<[f64; 3]> {
    let (t0, t1) = curve.domain();
    (0..=samples)
        .map(|i| curve.eval(t0 + (t1 - t0) * (i as f64 / samples as f64)))
        .collect()
}

fn polylines_to_projected_2d(
    plane: SketchPlane,
    polylines: &[Vec<[f64; 3]>],
) -> Vec<ProjectedCurve2D> {
    let mut out = Vec::new();
    for line3d in polylines {
        let mut pts2: Vec<[f64; 2]> = Vec::with_capacity(line3d.len());
        for &p3 in line3d {
            let p2 = project_3d_point(plane, p3);
            if pts2
                .last()
                .is_none_or(|prev| (p2[0] - prev[0]).hypot(p2[1] - prev[1]) >= MIN_PT_DIST_2D)
            {
                pts2.push(p2);
            }
        }
        if pts2.len() < 2 {
            continue;
        }
        if pts2.len() == 2 || is_collinear_2d(&pts2) {
            if let (Some(&a), Some(&b)) = (pts2.first(), pts2.last())
                && (b[0] - a[0]).hypot(b[1] - a[1]) >= MIN_PT_DIST_2D
            {
                out.push(ProjectedCurve2D::Segment(a, b));
            }
        } else {
            out.push(ProjectedCurve2D::Spline(downsample_points(&pts2, 16)));
        }
    }
    out
}

fn is_collinear_2d(pts: &[[f64; 2]]) -> bool {
    let (Some(&a), Some(&b)) = (pts.first(), pts.last()) else {
        return true;
    };
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = dx.hypot(dy);
    if len < MIN_PT_DIST_2D {
        return false;
    }
    pts.iter().all(|&p| {
        let cross = ((p[0] - a[0]) * dy - (p[1] - a[1]) * dx).abs() / len;
        cross <= STRAIGHT_CHORD_TOL
    })
}

fn downsample_points(pts: &[[f64; 2]], max_pts: usize) -> Vec<[f64; 2]> {
    if pts.len() <= max_pts {
        return pts.to_vec();
    }
    let last = pts.len() - 1;
    (0..max_pts)
        .map(|i| pts[(i * last) / (max_pts - 1)])
        .collect()
}
