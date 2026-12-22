// SPDX-License-Identifier: GPL-2.0-only
//! Sketch constraint authoring, entity enumeration, dimension listing, and DOF status wire handlers.

use super::{
    decode_wire_arguments, encode_wire_reply,
    sketch::{active_part, active_part_id},
    sketch_entity_input::resolve_sketch_id,
};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, wire::*};
use oblikovati_part::PartDocument;
use oblikovati_sketch::Sketch2D;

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
    let dims = collect_dimensions(doc, placed.geometry());
    encode_wire_reply(&ListDimensionsResult {
        dimensions: Some(dims),
    })
}

fn collect_dimensions(doc: &PartDocument, geom: &Sketch2D) -> Vec<DimensionInfo> {
    geom.dimension_parameters()
        .into_iter()
        .enumerate()
        .map(|(index, (cid, kind, pid))| build_dim_info(doc, geom, index as i64, cid, kind, pid))
        .collect()
}

fn build_dim_info(
    doc: &PartDocument,
    geom: &Sketch2D,
    index: i64,
    cid: u64,
    kind: &str,
    pid: u64,
) -> DimensionInfo {
    let (name, expression, param_val) = read_dim_param(doc, pid);
    DimensionInfo {
        index,
        name,
        kind: kind.into(),
        expression,
        value: geom
            .measure_dimension_raw(cid)
            .map_or(param_val, |(v, _)| v),
        driven: geom.dimension_is_reference_raw(cid),
        ..DimensionInfo::default()
    }
}

fn read_dim_param(doc: &PartDocument, pid: u64) -> (String, String, f64) {
    let Some(p) = doc.parameters().get(pid) else {
        return (String::new(), String::new(), 0.0);
    };
    let val = p.current_value().map_or(0.0, |q| q.value);
    (p.name.clone(), p.source.clone(), val)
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
