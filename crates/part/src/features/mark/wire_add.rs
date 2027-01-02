// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of a Mark.
use super::KIND_MARK;
use crate::{
    eval::EvaluatedPart,
    feature::mark::{
        MarkDefinition, MarkDirection, MarkGeometrySet, MarkMethod, MarkRecipe, MarkType, NO_VOLUME,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        feature_args::{index_arg, named_arg, require_unused, sole_solid_key},
        selection::{face_selection, find_body_by_key},
        spec::prelude::*,
        wire_helpers::sketch_at_index,
    },
    kernel::{MarkEligibility, check_mark_eligibility},
    sketch::{Sketch2D, SketchEntityId},
};

const MANY_SOLIDS: &str = "Mark is not supported when multiple solid bodies exist.";

pub(crate) const ARGS: ArgTable = ArgTable {
    integer: &["sketchIndex"],
    text: &["bodyKey"],
    boolean: &["automaticFaceChain"],
    list: &["entities", "faceRefs"],
    choice: &[
        ("type", &["surface", "through"]),
        ("method", &["project", "wrap"]),
    ],
    ..NO_ARGS
};

/// Mark the faces of one solid body with the curves of one sketch. The body does not change.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> AddedFeature {
    let recipe = mark_recipe(doc, eval, v)?;
    let mark = MarkDefinition::from_recipe(recipe).map_err(|e| wire_err(KIND_MARK, e))?;
    Ok((
        json_name(v, "Mark"),
        PartFeatureDefinition::Mark(mark.into()),
    ))
}

fn mark_recipe(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<MarkRecipe, DomainError> {
    let set = geometry_set(doc, v)?;
    let (method, faces) = target_faces(doc, eval, v)?;
    Ok(MarkRecipe {
        version: 1,
        body: marked_body(doc, eval, v, &faces)?,
        geometry_sets: vec![set],
        method,
        faces,
        automatic_face_chain: json_bool(v, "automaticFaceChain").unwrap_or(false),
        direction: MarkDirection::default(),
    })
}

const MARK_TYPES: &[(&str, MarkType)] = &[
    ("surface", MarkType::MarkSurface),
    ("through", MarkType::MarkThrough),
];

/// The curves of the sketch, and how deep they go.
fn geometry_set(doc: &PartDocument, v: &Value) -> Result<MarkGeometrySet, DomainError> {
    let sketch = sketch_at_index(doc, index_arg(v, "sketchIndex")?)?;
    let placed = doc.sketches().get(sketch);
    let placed = placed.map_err(|cause| wire_err("mark sketchIndex", cause))?;
    Ok(MarkGeometrySet {
        sketch,
        curves: marked_curves(v, placed.geometry())?,
        mark_type: named_arg(v, "type", MARK_TYPES, KIND_MARK)?,
    })
}

fn drawn_entities(sketch: &Sketch2D) -> Vec<SketchEntityId> {
    sketch
        .entity_ids()
        .iter()
        .copied()
        .filter(|id| sketch.point(*id).is_err() && !sketch.is_construction(*id).unwrap_or(true))
        .collect()
}

/// The curves of `entities`, or all curves of the sketch that are not construction geometry.
fn marked_curves(v: &Value, sketch: &Sketch2D) -> Result<Vec<SketchEntityId>, DomainError> {
    let raw = v.get("entities").cloned().unwrap_or_default();
    let given: Option<Vec<u64>> =
        serde_json::from_value(raw).map_err(|cause| wire_err("mark entities", cause))?;
    let curves: Vec<_> = match given {
        Some(given) => given.into_iter().map(SketchEntityId).collect(),
        None => drawn_entities(sketch),
    };
    let expected = "lines, circles, or arcs of the sketch; the engine has no other marks";
    match curves.iter().find(|id| !can_mark(sketch, **id)) {
        Some(id) => Err(wire_err(format!("mark entities item {}", id.0), expected)),
        None if curves.is_empty() => Err(wire_err("mark entities []", expected)),
        None => Ok(curves),
    }
}

fn can_mark(sketch: &Sketch2D, id: SketchEntityId) -> bool {
    sketch.line(id).is_ok() || sketch.circle(id).is_ok() || sketch.arc(id).is_ok()
}

fn wrap_target_faces(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<Vec<Vec<u8>>, DomainError> {
    let raw = v.get("faceRefs").cloned().unwrap_or_default();
    let refs: Option<Vec<String>> =
        serde_json::from_value(raw).map_err(|cause| wire_err("mark faceRefs", cause))?;
    let keys = decode_wire_refs(refs.as_deref(), "faceRefs")?;
    let part = eval.evaluate(doc)?;
    let picked = face_selection(&part, keys, None, "mark faceRefs")?;
    require_planar(&part, &picked.body, &picked.keys)?;
    Ok(picked.keys)
}

/// A wrap needs its faces; a projection finds the closest face by itself.
fn target_faces(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(MarkMethod, Vec<Vec<u8>>), DomainError> {
    let methods = [
        ("project", MarkMethod::ProjectToClosestFace),
        ("wrap", MarkMethod::WrapToFace),
    ];
    let method = named_arg(v, "method", &methods, KIND_MARK)?;
    if method == MarkMethod::ProjectToClosestFace {
        require_unused(v, &["faceRefs"], KIND_MARK)?;
        return Ok((method, Vec::new()));
    }
    Ok((method, wrap_target_faces(doc, eval, v)?))
}

/// The engine puts the curves on a face by projection. That is a wrap only on a planar face.
fn require_planar(part: &EvaluatedPart, body: &[u8], faces: &[Vec<u8>]) -> Result<(), DomainError> {
    let body = find_body_by_key(part, body, KIND_MARK)?;
    let (scope, guid) = (part.scope(), part.document_guid());
    let is_curved = |face: &&Vec<u8>| body.face_plane(scope, guid, face).is_err();
    match faces.iter().find(is_curved) {
        None => Ok(()),
        Some(_) => Err(wire_err(
            "mark method \"wrap\"",
            "planar faces; a wrap on a curved face is not available",
        )),
    }
}

fn marked_body(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
    faces: &[Vec<u8>],
) -> Result<Vec<u8>, DomainError> {
    let named = v.get("bodyKey").filter(|raw| !raw.is_null());
    if let Some(raw) = named {
        let key = decode_wire_ref(raw.as_str().unwrap_or_default(), "mark bodyKey")?;
        find_body_by_key(&eval.evaluate(doc)?, &key, "mark bodyKey")?;
        return Ok(key);
    }
    match faces.first() {
        Some(face) => owner_body_for_face(&eval.evaluate(doc)?, face, "mark faceRefs"),
        None => only_solid(doc, eval),
    }
}

/// The body of a mark without a selected body. The kernel gives the same text for a surface that
/// the user selects (#4432).
fn only_solid(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> Result<Vec<u8>, DomainError> {
    let part = eval.evaluate(doc)?;
    let bodies = part.evaluation().ordered_bodies();
    match check_mark_eligibility(part.scope(), part.document_guid(), bodies) {
        MarkEligibility::NoVolume => Err(wire_err(KIND_MARK, NO_VOLUME)),
        MarkEligibility::Eligible => sole_solid_key(doc, eval, KIND_MARK),
        MarkEligibility::MultipleSolidBodies { .. } => Err(wire_err(KIND_MARK, MANY_SOLIDS)),
    }
}
