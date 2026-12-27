// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for the coordinate frame of a finished sketch. The document keeps the authored
//! references, and the current replay gives the frame (#4426).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    features::wire_helpers::{axis_ref, decode_hex_bytes, point_ref, vec3_from, wire_err},
};
use oblikovati_api::wire::{
    METHOD_SKETCH_GET_COORDINATE_FRAME, METHOD_SKETCH_PREVIEW_COORDINATE_FRAME,
    METHOD_SKETCH_SET_COORDINATE_FRAME, SketchCoordinateFrameArgs, SketchCoordinateFrameEdit,
    SketchCoordinateFrameView, SketchFrameOrigin as OriginArgs,
};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::{DocumentSketchId, SketchFrameOrigin, SketchFrameTopologyOrigin};
use serde::de::DeserializeOwned;

const ORIGIN_SOURCES: &str = "exactly one of position, datumRef, topologyKey, sketchEntityKey";

pub(crate) fn try_dispatch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_SKETCH_GET_COORDINATE_FRAME => read_frame(doc, eval, json),
        METHOD_SKETCH_PREVIEW_COORDINATE_FRAME => preview_frame(doc, eval, json),
        METHOD_SKETCH_SET_COORDINATE_FRAME => change_frame(doc, eval, json),
        _ => return None,
    })
}

fn read_frame(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: SketchCoordinateFrameArgs = decode(json)?;
    let sketch = sketch_id(doc, args.sketch_index)?;
    encode(&frame_view(doc, eval, sketch, args.sketch_index)?)
}

/// The preview has the generation that a commit of the same edit must expect.
fn preview_frame(
    doc: &PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let mut copy = doc.clone();
    let mut view = edited_view(&mut copy, eval, json)?;
    view.generation = doc.generation();
    encode(&view)
}

fn change_frame(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    encode(&edited_view(doc, eval, json)?)
}

/// The frame of an edit that the current model cannot resolve is refused here.
fn edited_view(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<SketchCoordinateFrameView, DomainError> {
    let edit: SketchCoordinateFrameEdit = decode(json)?;
    let sketch = sketch_id(doc, edit.sketch_index)?;
    require_generation(doc, edit.expected_generation.as_deref().copied())?;
    let origin = edit.origin.as_deref().map(frame_origin).transpose()?;
    let alignment = edit.alignment.as_deref();
    let axis = alignment.map(|item| axis_ref(item.axis.trim()).map(|axis| (axis, item)));
    let axis = axis.transpose()?;
    doc.edit_sketches(|sketches, _, _| {
        sketches
            .change_frame(sketch, origin, axis)
            .map_err(|cause| wire_err("coordinate frame", cause))
    })?;
    frame_view(doc, eval, sketch, edit.sketch_index)
}

fn require_generation(doc: &PartDocument, expected: Option<u64>) -> Result<(), DomainError> {
    let current = doc.generation();
    match expected {
        Some(expected) if expected != current => Err(wire_err(
            format!("expectedGeneration {expected}"),
            format!("the current document generation {current}"),
        )),
        _ => Ok(()),
    }
}

fn frame_origin(origin: &OriginArgs) -> Result<SketchFrameOrigin, DomainError> {
    let position = origin.position.as_deref().filter(|at| !at.is_empty());
    let texts = [
        &origin.datum_ref,
        &origin.topology_key,
        &origin.sketch_entity_key,
    ];
    let [datum, topology, entity] = texts.map(|text| text.trim());
    match (position, datum, topology, entity) {
        (Some(at), "", "", "") => vec3_from(Some(at), [0.; 3]).map(SketchFrameOrigin::Position),
        (None, datum, "", "") if !datum.is_empty() => {
            point_ref(datum).map(SketchFrameOrigin::Datum)
        }
        (None, "", key, "") if !key.is_empty() => topology_origin(key),
        (None, "", "", key) if !key.is_empty() => Err(wire_err(
            format!("origin.sketchEntityKey {key:?}"),
            "a position, a work point, a vertex, or a circular edge; a sketch point cannot be the origin",
        )),
        _ => Err(wire_err(format!("origin {origin:?}"), ORIGIN_SOURCES)),
    }
}

fn topology_origin(key: &str) -> Result<SketchFrameOrigin, DomainError> {
    let bytes = decode_hex_bytes("origin.topologyKey", key)?;
    SketchFrameTopologyOrigin::new(bytes)
        .map(SketchFrameOrigin::Topology)
        .map_err(|cause| wire_err("origin.topologyKey", cause))
}

fn frame_view(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    sketch: DocumentSketchId,
    sketch_index: i64,
) -> Result<SketchCoordinateFrameView, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let plane = evaluated
        .sketch_plane(doc, sketch)
        .map_err(|cause| wire_err("coordinate frame", cause))?;
    let frame = plane.recipe();
    Ok(SketchCoordinateFrameView {
        sketch_index,
        generation: doc.generation(),
        origin: Some(frame.origin.to_vec()),
        x_axis: Some(frame.x_axis.to_vec()),
        y_axis: Some(frame.y_axis.to_vec()),
        normal: Some(plane.normal().to_vec()),
    })
}

fn sketch_id(doc: &PartDocument, index: i64) -> Result<DocumentSketchId, DomainError> {
    let sketch = doc.sketches().at_wire_index(index);
    sketch
        .map(|item| item.id())
        .map_err(|cause| wire_err("coordinate frame", cause))
}

fn decode<T: DeserializeOwned>(json: &str) -> Result<T, DomainError> {
    serde_json::from_str(json).map_err(|cause| wire_err("coordinate frame", cause))
}

fn encode(view: &SketchCoordinateFrameView) -> Result<String, DomainError> {
    serde_json::to_string(view).map_err(|cause| wire_err("coordinate frame", cause))
}
