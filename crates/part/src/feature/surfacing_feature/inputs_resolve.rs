// SPDX-License-Identifier: GPL-2.0-only
//! Rename-resilient geometry/surface/work-plane resolvers for associative Class-A surfacing
//! features (Section 1 / S14; #4248, #4251, #4252, #4253, #4261).

use super::OutputRole;
use super::analytic_promote::promote_feature_face_by_ref;
use super::inputs::SurfacingGeometryRef;
use super::inputs_face_key::{resolve_body_face_index, validate_single_patch_ref_key};
use super::replacement_chain::{ChainEnd, follow_surfacing_chain};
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
    snap: &DocumentSnapshot,
    r: &SurfacingGeometryRef,
    before: Option<FeatureId>,
) -> Result<NurbsCurve3D, String> {
    if let Some(known) = try_resolve_known_curve(snap, r, before) {
        return known;
    }
    resolve_model_edge(snap, r, before)
}

/// The curve of a sketch, or the evaluated curve that the reader `before` follows.
fn try_resolve_known_curve(
    snap: &DocumentSnapshot,
    r: &SurfacingGeometryRef,
    before: Option<FeatureId>,
) -> Option<Result<NurbsCurve3D, String>> {
    let live = snap.live_inputs.edge(before, r).cloned().map(Ok);
    live.or_else(|| try_resolve_sketch_curve(snap, r))
}

fn try_resolve_sketch_curve(
    snap: &DocumentSnapshot,
    r: &SurfacingGeometryRef,
) -> Option<Result<NurbsCurve3D, String>> {
    let SurfacingGeometryRef::SketchCurve {
        sketch,
        sketch_id,
        entity_index,
        reference_key,
    } = r
    else {
        return None;
    };
    let place = (
        entity_index.unwrap_or(0),
        entity_of(reference_key.as_deref()),
    );
    Some(resolve_sketch_curve(snap, sketch, *sketch_id, place))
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
    let mut t = unpack_surface_body_ref(r)?;
    let slice = feature_prefix_slice(snapshot, before_feature);
    let idx = find_feature_index(slice, t.name, t.feature_id)
        .ok_or_else(|| format!("referenced surface feature {:?} not found", t.name))?;
    let init = &slice[idx];
    if let Some(end) = follow_surfacing_chain(slice, idx, r) {
        (t.face_index, t.reference_key) = end.face(t.face_index, t.reference_key);
        return resolve_surfacing_chain_face(snapshot, &end, init.id(), &t);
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
    end: &ChainEnd<'_>,
    root: FeatureId,
    target: &SurfaceBodyTarget<'_>,
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    let (owners, name) = ((end.record.id(), root), end.record.name());
    let resolved = surface_inputs(snapshot, end)?;
    let eval_opts = resolved.eval_options();
    if let Ok(patch) = resolved.operation.build_patch_with_options(&eval_opts) {
        let tag = end.role.map(OutputRole::tag);
        validate_single_patch_ref_key((name, tag), target.reference_key, owners)?;
        return Ok((with_unit_domain(patch, end.definition)?, None));
    }
    let body = resolved
        .operation
        .build_body_model_with_options(&eval_opts)?;
    extract_body_face_patch(name, body, target, owners)
}

fn surface_inputs(
    snapshot: &DocumentSnapshot,
    end: &ChainEnd<'_>,
) -> Result<super::ResolvedSurfacingFeature, String> {
    if let Some(role) = end.role {
        return side_surface(snapshot, end, role);
    }
    let resolved = end
        .definition
        .resolve_full_with_snapshot(snapshot, Some(end.record.id()));
    Ok(resolved.unwrap_or_else(|_| end.definition.resolve()))
}

/// An additional body as the input of one surface.
fn side_surface(
    snapshot: &DocumentSnapshot,
    end: &ChainEnd<'_>,
    role: OutputRole,
) -> Result<super::ResolvedSurfacingFeature, String> {
    let made_by = Some(end.record.id());
    let side = end.definition.side_output(role, snapshot, made_by)?;
    refuse_curve(&side.operation, end.record.name(), role)?;
    Ok(super::ResolvedSurfacingFeature {
        operation: side.operation,
        mesh_options: None,
        boundary_options: None,
        sides: Vec::new(),
        role: Some(role),
    })
}

fn refuse_curve(
    made: &super::SurfacingOperation,
    name: &str,
    role: OutputRole,
) -> Result<(), String> {
    match made {
        super::SurfacingOperation::Curve3D { .. } => Err(format!(
            "{name:?}: body {role:?} is a curve, expected a surface"
        )),
        _ => Ok(()),
    }
}

/// The surfacing operations read their inputs from 0 to 1. A piece of a divided surface keeps its
/// part of the parameter range in its own body, thus a reader gets it with the range from 0 to 1.
fn with_unit_domain(
    patch: NurbsSurfacePatch,
    made_by: &super::SurfacingFeatureDefinition,
) -> Result<NurbsSurfacePatch, String> {
    match made_by.detach() {
        Some(_) => patch.normalized_domain(),
        None => Ok(patch),
    }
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
    let SurfacingGeometryRef::WorkPlane { plane, feature_id } = r else {
        return Err(format!("expected workPlane reference, got {r:?}"));
    };
    let name = plane.trim();
    if let Some(fid) = *feature_id {
        return eval_work_plane_by_id(&part, name, fid);
    }
    if let Some(origin_plane) = origin_work_plane(name) {
        return Ok(origin_plane);
    }
    let fid = find_feature_index(part.work_geometry.features(), name, None)
        .map(|i| part.work_geometry.features()[i].id())
        .ok_or_else(|| format!("referenced work plane {name:?} not found in document"))?;
    eval_work_plane_by_id(&part, name, fid)
}

fn origin_work_plane(name: &str) -> Option<([f64; 3], [f64; 3])> {
    let p = match name.to_ascii_lowercase().as_str() {
        "xy plane" | "xy" => crate::sketch::SketchPlane::xy(),
        "yz plane" | "yz" => crate::sketch::SketchPlane::yz(),
        "xz plane" | "xz" => crate::sketch::SketchPlane::xz(),
        _ => return None,
    };
    Some((p.recipe().origin, p.normal()))
}

fn eval_work_plane_by_id(
    snapshot: &DocumentSnapshot,
    plane_name: &str,
    fid: FeatureId,
) -> Result<([f64; 3], [f64; 3]), String> {
    let eval = snapshot
        .work_geometry
        .evaluate_work_geometry(&snapshot.parameters)
        .map_err(|e| format!("evaluate work planes for {plane_name:?}: {e}"))?;
    let plane = eval
        .plane(fid)
        .map_err(|e| format!("work plane {plane_name:?} ({fid:?}): {e}"))?;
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
    place: (usize, Option<SketchEntityId>),
) -> Result<NurbsCurve3D, String> {
    if let Some(placed) = find_placed_2d_sketch(snapshot, sketch_name, sketch_id) {
        return resolve_2d_sketch_curve(snapshot, placed, place);
    }
    if let Some(sp) = find_spatial_sketch(snapshot, sketch_name, sketch_id) {
        let name = sp.name().unwrap_or(sketch_name);
        return extract_spatial_sketch_curves(sp)?
            .into_iter()
            .nth(place.0)
            .ok_or_else(|| format!("3D sketch {name:?} has no curve at entityIndex {}", place.0));
    }
    Err(format!(
        "referenced sketch {sketch_name:?} (id={sketch_id:?}) not found in document"
    ))
}

fn find_placed_2d_sketch<'a>(
    snapshot: &'a DocumentSnapshot,
    sketch_name: &str,
    sketch_id: Option<DocumentSketchId>,
) -> Option<&'a crate::document_sketch::PlacedSketch> {
    match sketch_id {
        Some(sid) => snapshot.sketches.get(sid).ok(),
        None => snapshot
            .sketches
            .sketches()
            .iter()
            .find(|s| s.name() == sketch_name),
    }
}

fn find_spatial_sketch<'a>(
    snapshot: &'a DocumentSnapshot,
    sketch_name: &str,
    sketch_id: Option<DocumentSketchId>,
) -> Option<&'a crate::spatial_sketch::SpatialSketch> {
    match sketch_id {
        Some(sid) => snapshot.sketches.spatial(sid),
        None => snapshot
            .sketches
            .spatial_sketches()
            .iter()
            .find(|s| s.name() == Some(sketch_name)),
    }
}

fn resolve_2d_sketch_curve(
    snapshot: &DocumentSnapshot,
    placed: &crate::document_sketch::PlacedSketch,
    (entity_index, entity): (usize, Option<SketchEntityId>),
) -> Result<NurbsCurve3D, String> {
    let eval = snapshot
        .work_geometry
        .evaluate_work_geometry(&snapshot.parameters)
        .ok();
    let resolver = eval
        .as_ref()
        .map(|e| e as &dyn crate::document_sketch::SketchPlaneResolver);
    let plane = placed
        .plane(resolver)
        .map_err(|e| format!("resolve plane of sketch {:?}: {e}", placed.name()))?;
    if let Some(entity) = entity {
        return extract_sketch2d_entity_curve(placed.geometry(), plane, entity);
    }
    nth_2d_sketch_curve(placed, plane, entity_index)
}

fn nth_2d_sketch_curve(
    placed: &crate::document_sketch::PlacedSketch,
    plane: crate::sketch::SketchPlane,
    entity_index: usize,
) -> Result<NurbsCurve3D, String> {
    sketch2d_curves(placed.geometry(), plane)?
        .into_iter()
        .nth(entity_index)
        .map(|(_, curve)| curve)
        .ok_or_else(|| {
            format!(
                "sketch {:?} has no curve at entityIndex {entity_index}",
                placed.name()
            )
        })
}

fn resolve_model_edge(
    snapshot: &DocumentSnapshot,
    edge: &SurfacingGeometryRef,
    before_feature: Option<FeatureId>,
) -> Result<NurbsCurve3D, String> {
    match resolve_curve3d_feature(snapshot, edge, before_feature) {
        Some(curve) => curve,
        None => resolve_patch_edge(snapshot, edge, before_feature),
    }
}

fn first_face_ref(feature: &str, feature_id: Option<FeatureId>) -> SurfacingGeometryRef {
    SurfacingGeometryRef::SurfaceBody {
        feature: feature.to_owned(),
        feature_id,
        face_index: 0,
        reference_key: None,
    }
}

fn resolve_patch_edge(
    snapshot: &DocumentSnapshot,
    edge: &SurfacingGeometryRef,
    before_feature: Option<FeatureId>,
) -> Result<NurbsCurve3D, String> {
    let SurfacingGeometryRef::ModelEdge {
        feature,
        feature_id,
        edge_index,
        ..
    } = edge
    else {
        return Err(format!("expected a sketchCurve or modelEdge, got {edge:?}"));
    };
    let body_ref = first_face_ref(feature, *feature_id);
    let (patch, _) = resolve_surface_body_ref_before(snapshot, &body_ref, before_feature)?;
    sample_patch_boundary_edge(&patch, *edge_index)
}

/// The curve of a curve feature, or nothing when the feature makes no curve.
fn resolve_curve3d_feature(
    snapshot: &DocumentSnapshot,
    edge: &SurfacingGeometryRef,
    before_feature: Option<FeatureId>,
) -> Option<Result<NurbsCurve3D, String>> {
    let slice = feature_prefix_slice(snapshot, before_feature);
    let start = find_feature_index(slice, edge.body_feature_name()?, edge.bound_feature_id())?;
    let end = follow_surfacing_chain(slice, start, edge)?;
    match body_operation(snapshot, &end) {
        Ok(super::SurfacingOperation::Curve3D { curve, .. }) => Some(Ok(curve)),
        Ok(_) => None,
        Err(cause) => Some(Err(format!("{:?}: {cause}", end.record.name()))),
    }
}

/// The current operation of the body that a chain of edits ends with.
fn body_operation(
    snapshot: &DocumentSnapshot,
    end: &ChainEnd<'_>,
) -> Result<super::SurfacingOperation, String> {
    let made_by = Some(end.record.id());
    if let Some(role) = end.role {
        let side = end.definition.side_output(role, snapshot, made_by)?;
        return Ok(side.operation);
    }
    let current = end.definition.resolve_with_snapshot(snapshot, made_by);
    Ok(current.unwrap_or_else(|_| end.definition.operation().clone()))
}

fn sample_patch_boundary_edge(
    patch: &NurbsSurfacePatch,
    edge_index: usize,
) -> Result<NurbsCurve3D, String> {
    let ((u0, u1), (v0, v1)) = (patch.u_domain(), patch.v_domain());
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
