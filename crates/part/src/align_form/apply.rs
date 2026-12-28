// SPDX-License-Identifier: GPL-2.0-only
//! Apply an `Align Form` edit onto the active part's freeform cage (#4424).

use super::{FIELD_FLIP, FIELD_GEOMETRY, FIELD_MODE, FIELD_TARGET_PLANE, MODE_SYMMETRY};
use crate::{
    PartDocument, PartEvaluationService,
    document::FreeformCageEdits,
    document_editor::EditorValues,
    eval::EvaluatedPart,
    feature::{
        freeform::FreeformDefinition, part::PartFeatureDefinition,
        surfacing_feature::freeform_to_subd_cage,
    },
    features::wire_helpers::{ResolvedPlaneRef, resolve_origin_or_work_plane},
    kernel::ReferenceShape,
    surfacing::subd::SubdCage,
    vec3,
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;

pub(super) fn adopt(doc: &mut PartDocument, values: &EditorValues) -> Result<(), DomainError> {
    let geometry = required_selection(values, FIELD_GEOMETRY)?;
    let target = required_selection(values, FIELD_TARGET_PLANE)?;
    let flip = matches!(values.get(FIELD_FLIP), Some(PanelValue::Toggle(true)));
    let mode = match values.get(FIELD_MODE) {
        Some(PanelValue::Choice(choice)) => choice.as_str(),
        _ => super::MODE_VERTEX,
    };
    let evaluated = PartEvaluationService::new().evaluate(doc)?;
    let (origin, normal) = target_plane(doc, &evaluated, &target)?;
    let (feature_id, def) = find_freeform(doc, &geometry)?;
    let cage = current_cage(doc, feature_id, &def)?;
    let anchor = anchor_point(&evaluated, &cage, mode, &geometry)?;
    let shift = vec3::scale(normal, -vec3::dot(vec3::sub(anchor, origin), normal));
    doc.mutate_freeform_cage(feature_id, |edits| {
        apply_alignment(edits, &cage.vertices, shift, origin, normal, flip);
    });
    Ok(())
}

fn required_selection(values: &EditorValues, key: &str) -> Result<String, DomainError> {
    match values.get(key) {
        Some(PanelValue::Selection(items)) if !items.is_empty() => Ok(items[0].clone()),
        _ => Err(invalid(key, "a non-empty selection")),
    }
}

fn target_plane(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    reference: &str,
) -> Result<([f64; 3], [f64; 3]), DomainError> {
    if let Ok(resolved) = resolve_origin_or_work_plane(doc, reference, "target_plane") {
        return match resolved {
            ResolvedPlaneRef::Origin(origin) => Ok(origin.frame()),
            ResolvedPlaneRef::WorkPlane(id) => {
                let plane = evaluated.datum_plane(id)?;
                Ok((plane.recipe().origin, plane.normal()))
            }
        };
    }
    plane_from_reference_shape(evaluated, reference)
}

fn plane_from_reference_shape(
    evaluated: &EvaluatedPart,
    reference: &str,
) -> Result<([f64; 3], [f64; 3]), DomainError> {
    let key = strip_entity_prefix(reference.trim());
    if let Ok(ReferenceShape::Plane { at, normal, .. }) = evaluated.reference_shape(key) {
        return Ok((at, normal));
    }
    Err(invalid(
        "target_plane",
        "an origin plane (XY, YZ, or XZ), custom work plane, or planar face",
    ))
}

fn freeform_features(doc: &PartDocument) -> Vec<(u64, FreeformDefinition)> {
    doc.features()
        .features()
        .iter()
        .filter_map(|f| match f.definition() {
            PartFeatureDefinition::Freeform(def) => Some((f.id().0, (**def).clone())),
            _ => None,
        })
        .collect()
}

fn find_freeform(
    doc: &PartDocument,
    geometry: &str,
) -> Result<(u64, FreeformDefinition), DomainError> {
    let freeforms = freeform_features(doc);
    if let Some(idx) = parse_index_after(geometry, "freeform/") {
        if let Some(found) = freeforms.iter().find(|(id, _)| *id == idx as u64) {
            return Ok(found.clone());
        }
        if let Some(found) = freeforms.get(idx) {
            return Ok(found.clone());
        }
    }
    freeforms
        .into_iter()
        .last()
        .ok_or_else(|| invalid("geometry", "an active freeform body in the part"))
}

fn current_cage(
    doc: &PartDocument,
    feature_id: u64,
    def: &FreeformDefinition,
) -> Result<SubdCage, DomainError> {
    let mut cage = freeform_to_subd_cage(&doc.to_eval_snapshot(), def)
        .map_err(|cause| invalid("freeform", cause))?;
    if let Some(edits) = doc.freeform_cage(feature_id) {
        for (&idx, &delta) in &edits.vertex_offsets {
            if let Some(v) = cage.vertices.get_mut(idx) {
                *v = vec3::add(*v, delta);
            }
        }
    }
    Ok(cage)
}

fn anchor_point(
    evaluated: &EvaluatedPart,
    cage: &SubdCage,
    mode: &str,
    geometry: &str,
) -> Result<[f64; 3], DomainError> {
    if let Some(res) = cage_subentity_anchor(cage, geometry) {
        return res;
    }
    if let Some(point) = evaluated_pick_point(evaluated, geometry) {
        return Ok(point);
    }
    if mode == MODE_SYMMETRY && parse_index_after(geometry, "freeform/").is_some() {
        return points_centroid(&cage.vertices);
    }
    Err(invalid(
        "geometry",
        "a resolvable freeform vertex/face pick or evaluated viewport entity",
    ))
}

fn cage_subentity_anchor(cage: &SubdCage, geometry: &str) -> Option<Result<[f64; 3], DomainError>> {
    if geometry.contains("vertex/") {
        let pos = parse_index_after(geometry, "vertex/")
            .and_then(|idx| cage.vertices.get(idx).copied())
            .ok_or_else(|| invalid("geometry", "a valid freeform vertex index"));
        return Some(pos);
    }
    if geometry.contains("face/") {
        let center = parse_index_after(geometry, "face/")
            .and_then(|idx| cage.faces.get(idx))
            .map(|loop_ids| face_loop_centroid(&cage.vertices, loop_ids))
            .unwrap_or_else(|| Err(invalid("geometry", "a valid freeform face index")));
        return Some(center);
    }
    None
}

fn face_loop_centroid(verts: &[[f64; 3]], loop_ids: &[usize]) -> Result<[f64; 3], DomainError> {
    let pts: Option<Vec<[f64; 3]>> = loop_ids.iter().map(|&i| verts.get(i).copied()).collect();
    let pts = pts.ok_or_else(|| invalid("geometry", "valid vertex indices on freeform face"))?;
    points_centroid(&pts)
}

fn points_centroid(pts: &[[f64; 3]]) -> Result<[f64; 3], DomainError> {
    if pts.is_empty() {
        return Err(invalid("geometry", "a non-empty set of vertices"));
    }
    let sum = pts.iter().fold([0.0; 3], |acc, &v| vec3::add(acc, v));
    Ok(vec3::scale(sum, 1.0 / pts.len() as f64))
}

fn evaluated_pick_point(evaluated: &EvaluatedPart, geometry: &str) -> Option<[f64; 3]> {
    let key = strip_entity_prefix(geometry.trim());
    match evaluated.reference_shape(key).ok()? {
        ReferenceShape::Point { at }
        | ReferenceShape::Plane { at, .. }
        | ReferenceShape::Line { at, .. }
        | ReferenceShape::Cylinder { at, .. } => Some(at),
        ReferenceShape::Circle { center, .. } | ReferenceShape::Sphere { center, .. } => {
            Some(center)
        }
    }
}

fn strip_entity_prefix(text: &str) -> &str {
    for prefix in ["vertex:", "face:", "edge:", "point:"] {
        if let Some(rest) = text.strip_prefix(prefix) {
            return rest;
        }
    }
    text
}

fn apply_alignment(
    edits: &mut FreeformCageEdits,
    verts: &[[f64; 3]],
    shift: [f64; 3],
    origin: [f64; 3],
    normal: [f64; 3],
    flip: bool,
) {
    for (idx, &pos) in verts.iter().enumerate() {
        let shifted = vec3::add(pos, shift);
        let final_pos = if flip {
            let d = vec3::dot(vec3::sub(shifted, origin), normal);
            vec3::sub(shifted, vec3::scale(normal, 2.0 * d))
        } else {
            shifted
        };
        let entry = edits.vertex_offsets.entry(idx).or_insert([0.0; 3]);
        *entry = vec3::add(*entry, vec3::sub(final_pos, pos));
    }
}

fn parse_index_after(text: &str, prefix: &str) -> Option<usize> {
    let rest = text.split_once(prefix)?.1;
    let digits = rest.split('/').next()?;
    digits.parse::<usize>().ok()
}

fn invalid(subject: &str, expected: impl Into<String>) -> DomainError {
    DomainError::Validation {
        subject: format!("alignForm.{subject}"),
        expected: expected.into(),
    }
}
