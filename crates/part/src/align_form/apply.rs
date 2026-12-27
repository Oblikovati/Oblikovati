// SPDX-License-Identifier: GPL-2.0-only
//! Apply an `Align Form` edit onto the active part's freeform cage (#4424).

use super::{FIELD_FLIP, FIELD_GEOMETRY, FIELD_MODE, FIELD_TARGET_PLANE, MODE_VERTEX};
use crate::{
    PartDocument,
    document::FreeformCageEdits,
    document_editor::EditorValues,
    feature::{
        freeform::FreeformDefinition, part::PartFeatureDefinition,
        surfacing_feature::freeform_to_subd_cage,
    },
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
        _ => MODE_VERTEX,
    };
    let (origin, normal) = target_plane(&target)?;
    let (feature_id, def) = find_freeform(doc, &geometry)?;
    let verts = current_vertices(doc, feature_id, &def)?;
    let anchor = anchor_point(&verts, mode, &geometry);
    let shift = vec3::scale(normal, -vec3::dot(vec3::sub(anchor, origin), normal));
    doc.mutate_freeform_cage(feature_id, |edits| {
        apply_alignment(edits, &verts, shift, origin, normal, flip);
    });
    Ok(())
}

fn required_selection(values: &EditorValues, key: &str) -> Result<String, DomainError> {
    match values.get(key) {
        Some(PanelValue::Selection(items)) if !items.is_empty() => Ok(items[0].clone()),
        _ => Err(invalid(key, "a non-empty selection")),
    }
}

fn target_plane(reference: &str) -> Result<([f64; 3], [f64; 3]), DomainError> {
    let lower = reference.to_ascii_lowercase();
    if lower.ends_with("xy") || lower.contains("/xy") {
        return Ok(([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]));
    }
    if lower.ends_with("yz") || lower.contains("/yz") {
        return Ok(([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]));
    }
    if lower.ends_with("xz") || lower.contains("/xz") {
        return Ok(([0.0, 0.0, 0.0], [0.0, 1.0, 0.0]));
    }
    Err(invalid("target_plane", "an origin plane (XY, YZ, or XZ)"))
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
    if let Some(idx) = parse_index_after(geometry, "freeform/")
        && let Some(found) = freeforms.get(idx)
    {
        return Ok(found.clone());
    }
    freeforms
        .into_iter()
        .last()
        .ok_or_else(|| invalid("geometry", "an active freeform body in the part"))
}

fn current_vertices(
    doc: &PartDocument,
    feature_id: u64,
    def: &FreeformDefinition,
) -> Result<Vec<[f64; 3]>, DomainError> {
    let mut cage = freeform_to_subd_cage(&doc.to_eval_snapshot(), def)
        .map_err(|cause| invalid("freeform", cause))?;
    if let Some(edits) = doc.freeform_cage(feature_id) {
        for (&idx, &delta) in &edits.vertex_offsets {
            if let Some(v) = cage.vertices.get_mut(idx) {
                *v = vec3::add(*v, delta);
            }
        }
    }
    Ok(cage.vertices)
}

fn anchor_point(verts: &[[f64; 3]], mode: &str, geometry: &str) -> [f64; 3] {
    if mode == MODE_VERTEX
        && let Some(idx) = parse_index_after(geometry, "vertex/")
        && let Some(&pos) = verts.get(idx)
    {
        return pos;
    }
    if verts.is_empty() {
        return [0.0; 3];
    }
    let sum = verts.iter().fold([0.0; 3], |acc, &v| vec3::add(acc, v));
    vec3::scale(sum, 1.0 / verts.len() as f64)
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
