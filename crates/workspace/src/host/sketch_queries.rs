// SPDX-License-Identifier: GPL-2.0-only
//! Sketch constraint authoring, entity enumeration, dimension listing, and DOF status wire handlers.

use super::{
    decode_wire_arguments, encode_wire_reply,
    sketch::{active_part, active_part_id},
    sketch_entity_input::resolve_sketch_id,
};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, wire::*};

pub(super) fn constrain_add(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AddConstraintArgs = decode_wire_arguments(METHOD_SKETCH_ADD_CONSTRAINT, request)?;
    let id = active_part_id(ws)?;
    let (reply, _) = ws
        .edit_part(id, "Add Constraint", |doc| {
            let sketch = resolve_sketch_id(doc, args.sketch_index)?;
            doc.add_sketch_constraint(sketch, &args)
        })
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&reply)
}

pub(super) fn sketch_entities(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_wire_arguments(METHOD_SKETCH_ENTITIES, request)?;
    let doc = active_part(ws)?;
    let sketch_id = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
    let rows = doc.sketch_entity_infos(sketch_id);
    let rows = rows.map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&EnumerateEntitiesResult {
        entities: Some(rows),
    })
}

pub(super) fn sketch_dimensions(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_wire_arguments(METHOD_SKETCH_DIMENSIONS, request)?;
    let doc = active_part(ws)?;
    let sketch_id = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
    let placed = doc
        .sketches()
        .get(sketch_id)
        .map_err(|e| Error(e.to_string()))?;
    let source = |id: u64| {
        let parameter = doc.parameters().get(id)?;
        Some((parameter.name.clone(), parameter.source.clone()))
    };
    let dims = placed
        .geometry()
        .dimension_rows(source)
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&ListDimensionsResult {
        dimensions: Some(dims),
    })
}

pub(super) fn sketch_constraint_status(
    ws: &WorkspaceState,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_wire_arguments(METHOD_SKETCH_CONSTRAINT_STATUS, request)?;
    let doc = active_part(ws)?;
    let sid = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
    let result = doc
        .analyze_sketch_constraints(sid, super::sketch::SKETCH_SOLVE_TOL_CM)
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&result)
}
