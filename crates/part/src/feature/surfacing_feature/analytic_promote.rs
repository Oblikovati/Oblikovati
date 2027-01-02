// SPDX-License-Identifier: GPL-2.0-only
//! Analytic-to-NURBS promotion for non-`Surfacing` Part features (`NonParametricBase`,
//! `SketchPrism`, `SketchRevolve`, `SketchLoft`, `SketchSweep`, `BoundaryPatch`, `RuledSurface`,
//! `Freeform`, `Stitch`) so every Part surface/solid face interoperates seamlessly with Class-A
//! surfacing features (#4248, #4251, #4252, #4253, #4261).

#[cfg(test)]
pub(crate) use super::analytic_promote_sketch::extrude_curve_to_nurbs_patch;
use super::analytic_promote_sketch::{
    promote_sketch_loft_face, promote_sketch_prism_face, promote_sketch_revolve_face,
    promote_sketch_sweep_face,
};
use super::freeform_promote::{first_bspline_patch, promote_brep_body_face, promote_freeform_face};
use super::inputs::SurfacingGeometryRef;
use super::inputs_face_key::{
    resolve_body_face_index, resolve_prism_face_index, resolve_tagged_face_index,
};
use super::inputs_resolve::resolve_surface_body_ref_before;
use super::live_inputs::is_face_key;
use super::sketch_curves::extract_sketch2d_entity_curve;
use crate::feature::{
    AuthoredFeature, FeatureId,
    boundary_patch::BoundaryPatchDefinition,
    non_parametric_base::BrepBodyModel,
    sketch_prism::SketchPrismDefinition,
    stitch::StitchDefinition,
    thicken_offset::{ThickenDirection, ThickenOffsetDefinition},
    work_geometry::WorkGeometryDefinition,
};
use crate::history::DocumentSnapshot;
use crate::surfacing::{
    NurbsCurve3D,
    advanced_ops::{is_trimmed, offset_surface, set_planar},
    primary_surfaces::{NurbsSurfacePatch, skin_surface, square_coons_patch},
};

/// The name that the evaluated body of a ruled surface gives to its faces.
const RULED_TAGS: &[&str] = &["ruled-surface"];

/// Promote `face_index` of any non-`Surfacing` surface/solid Part feature into an exact NURBS patch.
#[cfg(test)]
pub(crate) fn promote_feature_face(
    snapshot: &DocumentSnapshot,
    record: &AuthoredFeature<WorkGeometryDefinition>,
    face_index: usize,
    before_feature: Option<FeatureId>,
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    promote_feature_face_by_ref(snapshot, record, (face_index, None), before_feature)
}

/// Promote a face of any non-`Surfacing` surface/solid Part feature into an exact NURBS patch,
/// resolving persistent `reference_key` before legacy `face_index`. `reader` is the feature that reads
/// the face.
pub(crate) fn promote_feature_face_by_ref(
    snap: &DocumentSnapshot,
    rec: &AuthoredFeature<WorkGeometryDefinition>,
    face: (usize, Option<&str>),
    reader: Option<FeatureId>,
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    use WorkGeometryDefinition as Def;
    let (id, n) = (rec.id(), rec.name());
    match rec.definition() {
        Def::NonParametricBase(d) => promote_npb_by_ref(snap, d.body_definition(), face, (id, n)),
        Def::SketchPrism(d) => promote_prism_by_ref(snap, d, face, (id, n)),
        Def::Freeform(d) => promote_freeform_face(snap, d, face, (id, n)),
        Def::RuledSurface(_) => promote_ruled_surface_face(snap, face, (id, n)),
        _ => match face.1.filter(|key| is_face_key(key)) {
            Some(key) => promote_evaluated_face(snap, rec, key, reader),
            None => promote_other_analytic_face(snap, rec, face.0, Some(id)),
        },
    }
}

/// The face with `key` of a body that the kernel made. Only the evaluated body knows which face has
/// the key: the number of a face is not the number of a profile curve (#4405).
fn promote_evaluated_face(
    snap: &DocumentSnapshot,
    rec: &AuthoredFeature<WorkGeometryDefinition>,
    key: &str,
    reader: Option<FeatureId>,
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    let name = rec.name();
    let face = snap.live_inputs.face(reader, rec.id(), key);
    let face = face.ok_or_else(|| {
        format!(
            "referenced feature {name:?}: face key {key:?}: expected a face of the computed body"
        )
    })?;
    let (surface, body) = promote_brep_body_face(face, 0, name)?;
    let has_trim = is_trimmed(&face.faces[0])?;
    Ok((surface, body.filter(|_| has_trim)))
}

fn promote_npb_by_ref(
    snap: &DocumentSnapshot,
    body: &BrepBodyModel,
    (face_index, ref_key): (usize, Option<&str>),
    (id, name): (FeatureId, &str),
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    let idx = resolve_body_face_index(
        &snap.live_inputs,
        body,
        (name, (id, id)),
        (face_index, ref_key),
    )?;
    promote_brep_body_face(body, idx, name)
}

fn promote_prism_by_ref(
    snap: &DocumentSnapshot,
    def: &SketchPrismDefinition,
    (face_index, ref_key): (usize, Option<&str>),
    (id, name): (FeatureId, &str),
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    let idx = resolve_prism_face_index(def, name, face_index, ref_key, id)?;
    promote_sketch_prism_face(snap, def, idx, name).map(|p| (p, None))
}

fn promote_other_analytic_face(
    snap: &DocumentSnapshot,
    rec: &AuthoredFeature<WorkGeometryDefinition>,
    fi: usize,
    before: Option<FeatureId>,
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    use WorkGeometryDefinition as Def;
    let n = rec.name();
    match rec.definition() {
        Def::SketchRevolve(d) => promote_sketch_revolve_face(snap, d, fi, n).map(|p| (p, None)),
        Def::SketchLoft(d) => promote_sketch_loft_face(snap, d, n).map(|p| (p, None)),
        Def::SketchSweep(d) => promote_sketch_sweep_face(snap, d, fi, n).map(|p| (p, None)),
        Def::BoundaryPatch(d) => promote_boundary_patch_face(snap, d, n),
        Def::Stitch(d) => promote_stitch_face(snap, d, fi, before, n),
        Def::ThickenOffset(d) => promote_thicken_offset_face(snap, d, fi, before, n),
        _ => Err(format!("referenced feature {n:?} has no promotable face")),
    }
}

fn promote_boundary_patch_face(
    snapshot: &DocumentSnapshot,
    def: &BoundaryPatchDefinition,
    name: &str,
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    let curves = collect_boundary_patch_curves(snapshot, def, name)?;
    match curves.as_slice() {
        [c0, c1, c2, c3] => square_coons_patch(c0, c1, c2, c3)
            .map(|p| (p, None))
            .map_err(|e| e.to_string()),
        [_, _, ..] => skin_surface(&curves)
            .map(|p| (p, None))
            .map_err(|e| e.to_string()),
        [_] => {
            let body = set_planar(&curves, 1e-3)?;
            Ok((first_bspline_patch(&body)?, Some(body)))
        }
        [] => Err(format!("boundaryPatch {name:?}: no boundary curves")),
    }
}

fn collect_boundary_patch_curves(
    snapshot: &DocumentSnapshot,
    def: &BoundaryPatchDefinition,
    name: &str,
) -> Result<Vec<NurbsCurve3D>, String> {
    let eval = snapshot
        .work_geometry
        .evaluate_work_geometry(&snapshot.parameters)
        .ok();
    let resolver = eval
        .as_ref()
        .map(|e| e as &dyn crate::document_sketch::SketchPlaneResolver);
    def.recipe()
        .edge_sets
        .iter()
        .flat_map(|s| &s.edges)
        .map(|edge| extract_boundary_edge(snapshot, resolver, (edge.sketch(), edge.entity()), name))
        .collect()
}

fn extract_boundary_edge(
    snapshot: &DocumentSnapshot,
    resolver: Option<&dyn crate::document_sketch::SketchPlaneResolver>,
    (sketch, entity): (
        crate::document_sketch::DocumentSketchId,
        crate::sketch::SketchEntityId,
    ),
    name: &str,
) -> Result<NurbsCurve3D, String> {
    let placed = snapshot
        .sketches
        .get(sketch)
        .map_err(|e| format!("boundaryPatch {name:?}: {e}"))?;
    let plane = placed
        .plane(resolver)
        .map_err(|e| format!("boundaryPatch {name:?}: {e}"))?;
    extract_sketch2d_entity_curve(placed.geometry(), plane, entity)
}

fn surface_body_ref_by_id(id: FeatureId, face_index: usize) -> SurfacingGeometryRef {
    SurfacingGeometryRef::SurfaceBody {
        feature: String::new(),
        feature_id: Some(id),
        face_index,
        reference_key: None,
    }
}

/// The edges, the type, and the direction of a ruled surface have their result only on the live
/// source body, thus the evaluated faces are the only correct answer.
fn promote_ruled_surface_face(
    snapshot: &DocumentSnapshot,
    (face_index, ref_key): (usize, Option<&str>),
    (id, name): (FeatureId, &str),
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    let sheet = snapshot.live_inputs.sheet(id);
    let sheet = sheet.ok_or_else(|| format!("ruledSurface {name:?}: expected a computed body"))?;
    let faces = sheet.faces.len();
    let face = resolve_tagged_face_index(faces, RULED_TAGS, name, face_index, ref_key, id)?;
    promote_brep_body_face(sheet, face, name)
}

fn promote_stitch_face(
    snapshot: &DocumentSnapshot,
    def: &StitchDefinition,
    face_index: usize,
    before_feature: Option<FeatureId>,
    name: &str,
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    let mut cursor = 0usize;
    for &src_id in def.surface_sources() {
        let r = surface_body_ref_by_id(src_id, 0);
        let first = resolve_surface_body_ref_before(snapshot, &r, before_feature)?;
        let count = first.1.as_ref().map_or(1, |b| b.faces.len().max(1));
        if face_index < cursor + count {
            return stitch_local_face(snapshot, src_id, face_index - cursor, first, before_feature);
        }
        cursor += count;
    }
    Err(stitch_oob_err(name, face_index, cursor))
}

fn stitch_oob_err(name: &str, face_index: usize, count: usize) -> String {
    format!("stitch {name:?}: face_index {face_index} out of range 0..{count}")
}

fn stitch_local_face(
    snapshot: &DocumentSnapshot,
    src_id: FeatureId,
    local_idx: usize,
    first: (NurbsSurfacePatch, Option<BrepBodyModel>),
    before_feature: Option<FeatureId>,
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    if local_idx == 0 {
        return Ok(first);
    }
    let local_ref = surface_body_ref_by_id(src_id, local_idx);
    resolve_surface_body_ref_before(snapshot, &local_ref, before_feature)
}

fn promote_thicken_offset_face(
    snapshot: &DocumentSnapshot,
    def: &ThickenOffsetDefinition,
    face_index: usize,
    before_feature: Option<FeatureId>,
    name: &str,
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    let key = def.faces().get(face_index).or_else(|| def.faces().first());
    let key = key.ok_or_else(|| format!("thickenOffset {name:?}: no source faces"))?;
    let src_ref = thicken_source_ref(def.body_source(), key);
    let (base, _) = resolve_surface_body_ref_before(snapshot, &src_ref, before_feature)?;
    let dist = thicken_signed_distance(def);
    let patch = if dist == 0.0 {
        base
    } else {
        offset_surface(&base, dist)?
    };
    Ok((patch, None))
}

fn thicken_source_ref(body_source: FeatureId, key: &[u8]) -> SurfacingGeometryRef {
    SurfacingGeometryRef::SurfaceBody {
        feature: String::new(),
        feature_id: Some(body_source),
        face_index: 0,
        reference_key: Some(crate::kernel::body_queries::hex_key(key)),
    }
}

fn thicken_signed_distance(def: &ThickenOffsetDefinition) -> f64 {
    match def.direction() {
        ThickenDirection::Negative => -def.distance(),
        ThickenDirection::Positive | ThickenDirection::Symmetric => def.distance(),
    }
}
