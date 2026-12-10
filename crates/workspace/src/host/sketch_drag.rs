// SPDX-License-Identifier: GPL-2.0-only
//! Certified constraint-preserving 2D sketch drag and move wire handlers (#4171).

use super::{
    decode_wire_arguments, encode_wire_reply,
    sketch::{active_part, active_part_id, resolve_sketch_id, sketch_err},
};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::{Dimension, DomainError};
use oblikovati_part::PartDocument;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPoint2D};

pub(super) fn sketch_transform(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: TransformSketchArgs = decode_wire_arguments(METHOD_SKETCH_TRANSFORM, request)?;
    match args.op.as_str() {
        "drag" => apply_certified_drag(ws, &args, true),
        "dragPreview" => apply_certified_drag(ws, &args, false),
        "move" => apply_certified_drag(ws, &args, true),
        other => Err(Error(format!(
            "sketch.transform op {other:?}: expected \"drag\", \"dragPreview\", or \"move\""
        ))),
    }
}

fn apply_certified_drag(
    ws: &mut WorkspaceState,
    args: &TransformSketchArgs,
    commit: bool,
) -> Result<Vec<u8>, Error> {
    let doc = active_part(ws)?;
    let sketch_id = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
    let geom = doc
        .sketches()
        .get(sketch_id)
        .map_err(|e| Error(e.to_string()))?
        .geometry();
    let targets = build_drag_targets(doc, geom, args)?;
    let certified = run_certified_drag(doc, geom, &targets)?;
    if !commit || certified.same_recipe(geom) {
        return encode_wire_reply(&TransformSketchResult::default());
    }
    let id = active_part_id(ws)?;
    ws.edit_part(id, "Drag Sketch Geometry", |part| {
        part.replace_sketch_geometry(sketch_id, certified.clone())
    })
    .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&TransformSketchResult::default())
}

fn run_certified_drag(
    doc: &PartDocument,
    geom: &Sketch2D,
    targets: &[SketchPoint2D],
) -> Result<Sketch2D, Error> {
    match geom
        .certify_constrained_drag_candidate(doc.parameters(), &[], targets)
        .map_err(|e| Error(e.to_string()))?
    {
        Ok(candidate) => Ok(candidate),
        Err(reason) => Err(Error(format!(
            "sketch.transform certified drag declined: {reason}"
        ))),
    }
}

fn build_drag_targets(
    doc: &PartDocument,
    geom: &Sketch2D,
    args: &TransformSketchArgs,
) -> Result<Vec<SketchPoint2D>, Error> {
    let entities = args.entities.as_deref().unwrap_or_default();
    if entities.is_empty() {
        return Err(Error(
            "sketch.transform entities []: expected at least one point or entity id".into(),
        ));
    }
    let delta = decode_vector_cm(doc, args.vector.as_deref().unwrap_or_default())?;
    let mut point_ids = Vec::new();
    for &raw in entities {
        collect_entity_points(geom, SketchEntityId(raw), &mut point_ids)
            .map_err(|e| Error(e.to_string()))?;
    }
    point_ids.sort_by_key(|id| id.0);
    point_ids.dedup();
    point_ids
        .into_iter()
        .map(|id| shifted_target(geom, id, delta))
        .collect()
}

fn collect_entity_points(
    geom: &Sketch2D,
    id: SketchEntityId,
    out: &mut Vec<SketchEntityId>,
) -> Result<(), DomainError> {
    if geom.point(id).is_ok() {
        out.push(id);
        return Ok(());
    }
    if let Ok(line) = geom.line(id) {
        out.extend(line.endpoints);
        return Ok(());
    }
    if let Some(circle) = geom.circles().iter().find(|c| c.id == id) {
        out.push(circle.center);
        return Ok(());
    }
    Err(sketch_err(format!("owned sketch entity {id:?}")))
}

fn shifted_target(
    geom: &Sketch2D,
    id: SketchEntityId,
    delta: [f64; 2],
) -> Result<SketchPoint2D, Error> {
    let pt = geom.point(id).map_err(|e| Error(e.to_string()))?;
    Ok(SketchPoint2D {
        id,
        position: [pt.position[0] + delta[0], pt.position[1] + delta[1]],
    })
}

fn decode_vector_cm(doc: &PartDocument, raw: &[f64]) -> Result<[f64; 2], Error> {
    if raw.len() != 2 || !raw[0].is_finite() || !raw[1].is_finite() {
        return Err(Error(format!(
            "sketch.transform vector {raw:?}: expected [dx, dy] with finite coordinates"
        )));
    }
    let units = doc.parameters().units();
    let dx = units.from_preferred(raw[0], Dimension::Length).value;
    let dy = units.from_preferred(raw[1], Dimension::Length).value;
    Ok([dx, dy])
}
