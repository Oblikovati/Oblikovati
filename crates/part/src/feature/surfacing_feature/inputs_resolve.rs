// SPDX-License-Identifier: GPL-2.0-only
//! Rename-resilient geometry/surface/work-plane resolvers for associative Class-A surfacing
//! features (Section 1 / S14; #4248, #4251, #4252, #4253, #4261).

use super::analytic_promote::promote_feature_face_by_ref;
use super::inputs::SurfacingGeometryRef;
use super::inputs_face_key::{resolve_body_face_index, validate_single_patch_ref_key};
use super::sketch_curves::{
    extract_sketch2d_entity_curve, extract_spatial_sketch_curves, sketch2d_curves,
};
use crate::document_sketch::DocumentSketchId;
use crate::feature::{
    AuthoredFeature, FeatureId, non_parametric_base::BrepBodyModel,
    work_geometry::WorkGeometryDefinition, work_plane::WorkPlaneResolver,
};
use crate::history::DocumentSnapshot;
use crate::sketch::SketchEntityId;
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;

/// Resolve a `SurfacingGeometryRef` (sketch curve or model edge) into a 3D `NurbsCurve3D`
/// from the active Part document snapshot.
pub fn resolve_curve_ref<S: crate::eval_source::PartEvalSource + ?Sized>(
    snapshot: &S,
    r: &SurfacingGeometryRef,
) -> Result<NurbsCurve3D, String> {
    resolve_curve_ref_before(&snapshot.to_part_eval_snapshot(), r, None)
}

/// Resolve a `SurfacingGeometryRef` curve strictly before `before_feature`.
pub(crate) fn resolve_curve_ref_before(
    snapshot: &DocumentSnapshot,
    r: &SurfacingGeometryRef,
    before_feature: Option<FeatureId>,
) -> Result<NurbsCurve3D, String> {
    match r {
        SurfacingGeometryRef::SketchCurve {
            sketch,
            sketch_id,
            entity_index,
            reference_key,
        } => {
            let place = (
                entity_index.unwrap_or(0),
                entity_of(reference_key.as_deref()),
            );
            resolve_sketch_curve(snapshot, sketch, *sketch_id, place)
        }
        SurfacingGeometryRef::ModelEdge {
            feature,
            feature_id,
            edge_index,
            ..
        } => resolve_model_edge(snapshot, feature, *feature_id, *edge_index, before_feature),
        other => Err(format!(
            "expected sketchCurve or modelEdge reference, got {other:?}"
        )),
    }
}

/// Resolve a `SurfacingGeometryRef` (surface body/face) into its latest `(NurbsSurfacePatch, Option<BrepBodyModel>)`
/// from the active Part `DocumentSnapshot`. The `BrepBodyModel` is returned as `Some` when the
/// latest evaluated body carries existing trim loops or multi-face topology (CAR-02).
pub fn resolve_surface_body_ref<S: crate::eval_source::PartEvalSource + ?Sized>(
    snapshot: &S,
    r: &SurfacingGeometryRef,
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    resolve_surface_body_ref_before(&snapshot.to_part_eval_snapshot(), r, None)
}

struct SurfaceBodyTarget<'a> {
    name: &'a str,
    feature_id: Option<FeatureId>,
    face_index: usize,
    reference_key: Option<&'a str>,
}

/// Resolve a `SurfacingGeometryRef` strictly before `before_feature` (used during deterministic replay),
/// supporting both `Surfacing` features (following in-place edits by ID or name) and analytic/solid features.
pub(crate) fn resolve_surface_body_ref_before(
    snapshot: &DocumentSnapshot,
    r: &SurfacingGeometryRef,
    before_feature: Option<FeatureId>,
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    let t = unpack_surface_body_ref(r)?;
    let slice = feature_prefix_slice(snapshot, before_feature);
    let idx = find_feature_index(slice, t.name, t.feature_id)
        .ok_or_else(|| format!("referenced surface feature {:?} not found", t.name))?;
    let init = &slice[idx];
    if let Some((rec, def)) = follow_surfacing_chain(slice, idx) {
        return resolve_surfacing_chain_face(snapshot, (rec.id(), init.id()), rec.name(), def, &t);
    }
    let id = Some(init.id());
    promote_feature_face_by_ref(snapshot, init, t.face_index, t.reference_key, id)
}

fn unpack_surface_body_ref(r: &SurfacingGeometryRef) -> Result<SurfaceBodyTarget<'_>, String> {
    match r {
        SurfacingGeometryRef::SurfaceBody {
            feature,
            feature_id,
            face_index,
            reference_key,
        } => Ok(SurfaceBodyTarget {
            name: feature.as_str(),
            feature_id: *feature_id,
            face_index: *face_index,
            reference_key: reference_key.as_deref(),
        }),
        other => Err(format!("expected surfaceBody reference, got {other:?}")),
    }
}

fn resolve_surfacing_chain_face(
    snapshot: &DocumentSnapshot,
    owners: (FeatureId, FeatureId),
    name: &str,
    def: &super::SurfacingFeatureDefinition,
    target: &SurfaceBodyTarget<'_>,
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    let resolved = def
        .resolve_full_with_snapshot(snapshot, Some(owners.0))
        .unwrap_or_else(|_| def.resolve());
    let eval_opts = resolved.eval_options();
    if let Ok(patch) = resolved.operation.build_patch_with_options(&eval_opts) {
        validate_single_patch_ref_key(name, target.reference_key, owners)?;
        return Ok((patch, None));
    }
    let body = resolved
        .operation
        .build_body_model_with_options(&eval_opts)?;
    extract_body_face_patch(name, body, target, owners)
}

fn extract_body_face_patch(
    name: &str,
    body: BrepBodyModel,
    t: &SurfaceBodyTarget<'_>,
    owners: (FeatureId, FeatureId),
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    let i = resolve_body_face_index(&body, name, t.face_index, t.reference_key, owners)?;
    let bs = body_face_bspline(&body, name, i)?;
    let patch = NurbsSurfacePatch::from_bspline_surface_model(bs).map_err(|e| e.to_string())?;
    let has_trims = body.faces.iter().any(|f| !f.loops.is_empty());
    Ok((patch, has_trims.then_some(body)))
}

fn body_face_bspline<'a>(
    body: &'a BrepBodyModel,
    name: &str,
    idx: usize,
) -> Result<&'a crate::feature::non_parametric_base::BsplineSurfaceModel, String> {
    let n = body.faces.len();
    let face = body
        .faces
        .get(idx)
        .ok_or_else(|| format!("{name:?}: face {idx} out of 0..{n}"))?;
    face.surface
        .bspline
        .as_ref()
        .ok_or_else(|| format!("{name:?}: face[{idx}] not NURBS"))
}

/// Resolve a `SurfacingGeometryRef` (surface body/face) into a `NurbsSurfacePatch`
/// from the active Part `DocumentSnapshot` (following any in-place surfacing edits).
pub fn resolve_surface_ref<S: crate::eval_source::PartEvalSource + ?Sized>(
    snapshot: &S,
    r: &SurfacingGeometryRef,
) -> Result<NurbsSurfacePatch, String> {
    resolve_surface_body_ref(snapshot, r).map(|(patch, _)| patch)
}

/// Resolve a `WorkPlane` reference into `(origin, normal)` from the active Part document snapshot.
pub fn resolve_work_plane_ref<S: crate::eval_source::PartEvalSource + ?Sized>(
    snapshot: &S,
    r: &SurfacingGeometryRef,
) -> Result<([f64; 3], [f64; 3]), String> {
    let part = snapshot.to_part_eval_snapshot();
    let snapshot = &part;
    let (plane_name, feature_id) = match r {
        SurfacingGeometryRef::WorkPlane { plane, feature_id } => (plane.trim(), *feature_id),
        other => return Err(format!("expected workPlane reference, got {other:?}")),
    };
    if let Some(fid) = feature_id {
        let eval = snapshot
            .work_geometry
            .evaluate_work_geometry(&snapshot.parameters)
            .map_err(|e| format!("evaluate work planes for {plane_name:?}: {e}"))?;
        let plane = eval
            .plane(fid)
            .map_err(|e| format!("work plane {plane_name:?} ({fid:?}): {e}"))?;
        return Ok((plane.recipe().origin, plane.normal()));
    }
    match plane_name.to_ascii_lowercase().as_str() {
        "xy plane" | "xy" => {
            let p = crate::sketch::SketchPlane::xy();
            return Ok((p.recipe().origin, p.normal()));
        }
        "yz plane" | "yz" => {
            let p = crate::sketch::SketchPlane::yz();
            return Ok((p.recipe().origin, p.normal()));
        }
        "xz plane" | "xz" => {
            let p = crate::sketch::SketchPlane::xz();
            return Ok((p.recipe().origin, p.normal()));
        }
        _ => {}
    }
    let eval = snapshot
        .work_geometry
        .evaluate_work_geometry(&snapshot.parameters)
        .map_err(|e| format!("evaluate work planes for {plane_name:?}: {e}"))?;
    let record = snapshot
        .work_geometry
        .features()
        .iter()
        .find(|f| f.name() == plane_name)
        .ok_or_else(|| format!("referenced work plane {plane_name:?} not found in document"))?;
    let plane = eval
        .plane(record.id())
        .map_err(|e| format!("work plane {plane_name:?}: {e}"))?;
    Ok((plane.recipe().origin, plane.normal()))
}

pub(super) fn feature_prefix_slice(
    snapshot: &DocumentSnapshot,
    before_feature: Option<FeatureId>,
) -> &[AuthoredFeature<WorkGeometryDefinition>] {
    let features = snapshot.work_geometry.features();
    let end_idx = match before_feature {
        Some(stop_id) => features
            .iter()
            .position(|f| f.id() == stop_id)
            .unwrap_or(features.len()),
        None => features.len(),
    };
    &features[..end_idx]
}

fn find_feature_index(
    slice: &[AuthoredFeature<WorkGeometryDefinition>],
    name: &str,
    id: Option<FeatureId>,
) -> Option<usize> {
    if let Some(fid) = id {
        return slice.iter().position(|f| f.id() == fid);
    }
    slice.iter().position(|f| f.name() == name)
}

pub(super) fn follow_surfacing_chain(
    slice: &[AuthoredFeature<WorkGeometryDefinition>],
    start_idx: usize,
) -> Option<(
    &AuthoredFeature<WorkGeometryDefinition>,
    &super::SurfacingFeatureDefinition,
)> {
    let initial = &slice[start_idx];
    let mut current_rec = initial;
    let mut current_def = match initial.definition() {
        WorkGeometryDefinition::Surfacing(def) => Some(def.as_ref()),
        _ => None,
    };
    let root_id = initial.id();
    let root_name = initial.name();
    let mut current_id = root_id;
    let mut current_name = root_name;
    for later in &slice[(start_idx + 1)..] {
        if let WorkGeometryDefinition::Surfacing(def) = later.definition() {
            let matches_target = match def.in_place_target_feature_id() {
                Some(tid) => tid == current_id || tid == root_id,
                None => def
                    .in_place_target_feature_name()
                    .is_some_and(|t| t == current_name || t == root_name),
            };
            if matches_target {
                current_rec = later;
                current_def = Some(def.as_ref());
                current_id = later.id();
                current_name = later.name();
            }
        }
    }
    current_def.map(|def| (current_rec, def))
}

/// The entity in `entity/<n>`. It selects the same curve after the sketch changes; a position
/// does not.
fn entity_of(reference_key: Option<&str>) -> Option<SketchEntityId> {
    let number = reference_key?.strip_prefix("entity/")?;
    number.parse().ok().map(SketchEntityId)
}

fn resolve_sketch_curve(
    snapshot: &DocumentSnapshot,
    sketch_name: &str,
    sketch_id: Option<DocumentSketchId>,
    (entity_index, entity): (usize, Option<SketchEntityId>),
) -> Result<NurbsCurve3D, String> {
    let placed_2d = match sketch_id {
        Some(sid) => snapshot.sketches.get(sid).ok(),
        None => snapshot
            .sketches
            .sketches()
            .iter()
            .find(|s| s.name() == sketch_name),
    };
    if let Some(placed) = placed_2d {
        let eval = snapshot
            .work_geometry
            .evaluate_work_geometry(&snapshot.parameters)
            .ok();
        let plane = placed
            .plane(
                eval.as_ref()
                    .map(|e| e as &dyn crate::document_sketch::SketchPlaneResolver),
            )
            .map_err(|e| format!("resolve plane of sketch {:?}: {e}", placed.name()))?;
        if let Some(entity) = entity {
            return extract_sketch2d_entity_curve(placed.geometry(), plane, entity);
        }
        let mut curves = sketch2d_curves(placed.geometry(), plane)?.into_iter();
        return curves
            .nth(entity_index)
            .map(|(_, curve)| curve)
            .ok_or_else(|| {
                format!(
                    "sketch {:?} has no curve at entityIndex {entity_index}",
                    placed.name()
                )
            });
    }
    let spatial = match sketch_id {
        Some(sid) => snapshot.sketches.spatial(sid),
        None => snapshot
            .sketches
            .spatial_sketches()
            .iter()
            .find(|s| s.name() == Some(sketch_name)),
    };
    if let Some(sp) = spatial {
        let curves = extract_spatial_sketch_curves(sp)?;
        return curves.into_iter().nth(entity_index).ok_or_else(|| {
            format!(
                "3D sketch {:?} has no curve at entityIndex {entity_index}",
                sp.name().unwrap_or(sketch_name)
            )
        });
    }
    Err(format!(
        "referenced sketch {sketch_name:?} (id={sketch_id:?}) not found in document"
    ))
}

fn resolve_model_edge(
    snapshot: &DocumentSnapshot,
    feature_name: &str,
    feature_id: Option<FeatureId>,
    edge_index: usize,
    before_feature: Option<FeatureId>,
) -> Result<NurbsCurve3D, String> {
    let slice = feature_prefix_slice(snapshot, before_feature);
    if let Some(idx) = find_feature_index(slice, feature_name, feature_id)
        && let Some((latest_rec, latest_def)) = follow_surfacing_chain(slice, idx)
    {
        let op = latest_def
            .resolve_with_snapshot(snapshot, Some(latest_rec.id()))
            .unwrap_or_else(|_| latest_def.operation().clone());
        if let super::SurfacingOperation::Curve3D { curve, .. } = op {
            return Ok(curve);
        }
    }
    let (patch, _) = resolve_surface_body_ref_before(
        snapshot,
        &SurfacingGeometryRef::SurfaceBody {
            feature: feature_name.to_string(),
            feature_id,
            face_index: 0,
            reference_key: None,
        },
        before_feature,
    )?;
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let samples = 8usize;
    let pts: Vec<[f64; 3]> = (0..=samples)
        .map(|i| {
            let t = (i as f64) / (samples as f64);
            match edge_index % 4 {
                0 => patch.eval(u0 + t * (u1 - u0), v0),
                1 => patch.eval(u1, v0 + t * (v1 - v0)),
                2 => patch.eval(u0 + t * (u1 - u0), v1),
                _ => patch.eval(u0, v0 + t * (v1 - v0)),
            }
        })
        .collect();
    NurbsCurve3D::from_cvs(3.min(pts.len() - 1), pts, None)
}
