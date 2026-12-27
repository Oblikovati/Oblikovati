// SPDX-License-Identifier: GPL-2.0-only
//! Sketch dimensional constraint (`sketch.addDimension`) and constrained rectangle
//! (`sketch.rectangle`) wire handlers for `WorkspaceHost` (#3857).

use super::{
    decode_wire_arguments, encode_wire_reply,
    sketch::{active_part_id, sketch_err},
    sketch_entity_input::resolve_sketch_id,
};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::{Document, DomainError};
use oblikovati_part::PartDocument;
use oblikovati_sketch::{Sketch2D, SketchEntityId};

/// Handle `METHOD_SKETCH_ADD_DIMENSION` on the active Part document.
pub(super) fn sketch_add_dimension(
    ws: &mut WorkspaceState,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: AddDimensionArgs = decode_wire_arguments(METHOD_SKETCH_ADD_DIMENSION, request)?;
    let id = active_part_id(ws)?;
    let (res, _) = ws
        .edit_part(id, "Add Dimension", |doc| {
            let sketch = resolve_sketch_id(doc, args.sketch_index)?;
            doc.add_sketch_dimension(sketch, &args)
        })
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&res)
}

/// Handle `METHOD_SKETCH_RECTANGLE` on the active Part document: builds a fully constrained
/// (`DOF = 0`) origin-anchored rectangle driven by `width` and `height` expressions.
pub(super) fn sketch_rectangle(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchRectangleArgs = decode_wire_arguments(METHOD_SKETCH_RECTANGLE, request)?;
    let id = active_part_id(ws)?;
    let (res, _) = ws
        .edit_part(id, "Sketch Rectangle", |doc| apply_rectangle(doc, &args))
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&res)
}

fn clone_sketch_geometry(
    doc: &PartDocument,
    sketch_id: oblikovati_sketch::DocumentSketchId,
) -> Result<Sketch2D, DomainError> {
    Ok(doc
        .sketches()
        .get(sketch_id)
        .map_err(sketch_err)?
        .geometry()
        .clone())
}

fn bind_dimension_parameter(
    doc: &mut PartDocument,
    expression: &str,
) -> Result<(u64, String, f64), DomainError> {
    let trimmed = expression.trim();
    if trimmed.is_empty() {
        return Err(sketch_err("dimension expression: expected non-empty value"));
    }
    doc.add_model_parameter(trimmed)
}

fn apply_rectangle(
    doc: &mut PartDocument,
    args: &SketchRectangleArgs,
) -> Result<SketchRectangleResult, DomainError> {
    let sketch_id = resolve_sketch_id(doc, args.sketch_index)?;
    let (w_param, w_cm) = bind_positive_dim(doc, "width", &args.width)?;
    let (h_param, h_cm) = bind_positive_dim(doc, "height", &args.height)?;
    let mut geom = clone_sketch_geometry(doc, sketch_id)?;
    let pts = insert_rect_loop(doc, &mut geom, w_cm, h_cm)?;
    constrain_rect_loop(doc, &mut geom, pts, [w_param, h_param])?;
    doc.replace_sketch_geometry(sketch_id, geom)?;
    Ok(SketchRectangleResult {
        sketch_index: args.sketch_index,
        profiles: 1,
    })
}

fn bind_positive_dim(
    doc: &mut PartDocument,
    label: &str,
    expr: &str,
) -> Result<(u64, f64), DomainError> {
    let (param_id, _, cm) = bind_dimension_parameter(doc, expr)?;
    if cm <= 0.0 {
        return Err(sketch_err(format!(
            "rectangle {label}={cm}: expected positive dimension"
        )));
    }
    Ok((param_id, cm))
}

fn insert_rect_loop(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    w_cm: f64,
    h_cm: f64,
) -> Result<[SketchEntityId; 4], DomainError> {
    let coords = [[0.0, 0.0], [w_cm, 0.0], [w_cm, h_cm], [0.0, h_cm]];
    let mut pts = [SketchEntityId(0); 4];
    for (slot, pos) in pts.iter_mut().zip(coords) {
        let id = SketchEntityId(doc.base_mut().reservations_mut().allocate()?);
        geom.add_point(id, pos).map_err(sketch_err)?;
        *slot = id;
    }
    for i in 0..4 {
        let lid = SketchEntityId(doc.base_mut().reservations_mut().allocate()?);
        geom.add_line(lid, [pts[i], pts[(i + 1) % 4]])
            .map_err(sketch_err)?;
    }
    Ok(pts)
}

fn constrain_rect_loop(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    pts: [SketchEntityId; 4],
    params: [u64; 2],
) -> Result<(), DomainError> {
    let cids: Vec<u64> = (0..7)
        .map(|_| doc.base_mut().reservations_mut().allocate())
        .collect::<Result<_, _>>()?;
    geom.add_ground_point(cids[0], pts[0]).map_err(sketch_err)?;
    add_rect_orientation_constraints(geom, &cids[1..5], pts)?;
    geom.add_axis_distance_constraint(cids[5], [pts[0], pts[1]], params[0], true)
        .map_err(sketch_err)?;
    geom.add_axis_distance_constraint(cids[6], [pts[0], pts[3]], params[1], false)
        .map_err(sketch_err)
}

fn add_rect_orientation_constraints(
    geom: &mut Sketch2D,
    cids: &[u64],
    pts: [SketchEntityId; 4],
) -> Result<(), DomainError> {
    for (cid, pair) in [(cids[0], [pts[0], pts[1]]), (cids[1], [pts[3], pts[2]])] {
        geom.add_horizontal_constraint(cid, pair)
            .map_err(sketch_err)?;
    }
    for (cid, pair) in [(cids[2], [pts[1], pts[2]]), (cids[3], [pts[0], pts[3]])] {
        geom.add_vertical_constraint(cid, pair)
            .map_err(sketch_err)?;
    }
    Ok(())
}
