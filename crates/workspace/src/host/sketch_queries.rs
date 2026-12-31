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

pub(super) fn constrain_add(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AddConstraintArgs = decode_wire_arguments(METHOD_SKETCH_ADD_CONSTRAINT, request)?;
    let id = active_part_id(ws)?;
    let (reply, _) = ws
        .edit_part(id, "Add Constraint", |doc| {
            let sketch = resolve_sketch_id(doc, args.sketch_index)?;
            crate::workspace_sketch_relation::add_program_constraint(doc, sketch, &args)
        })
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&reply)
}

pub(super) fn sketch_entities(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_wire_arguments(METHOD_SKETCH_ENTITIES, request)?;
    let doc = located_part(ws)?;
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

/// The active part, after its sketches on bodies have their places (#4430).
fn located_part(ws: &mut WorkspaceState) -> Result<&PartDocument, Error> {
    let id = active_part_id(ws)?;
    let located = ws.locate_body_sketches(id);
    located.map_err(|cause| Error(cause.to_string()))?;
    active_part(ws)
}

pub(super) fn sketch_constraint_status(
    ws: &mut WorkspaceState,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_wire_arguments(METHOD_SKETCH_CONSTRAINT_STATUS, request)?;
    let doc = located_part(ws)?;
    let sid = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
    let placed = doc.sketches().get(sid).map_err(|e| Error(e.to_string()))?;
    let mut projections = placed.geometry_projections().iter();
    let mut result = if projections.any(|p| p.ground_constraint.is_none()) {
        analyze_with_unconstrained_projections(doc, placed)?
    } else {
        doc.analyze_sketch_constraints(sid, super::sketch::SKETCH_SOLVE_TOL_CM)
            .map_err(|e| Error(e.to_string()))?
    };
    result.dof += placed.image_freedom() as i64;
    encode_wire_reply(&result)
}

fn analyze_with_unconstrained_projections(
    doc: &PartDocument,
    placed: &oblikovati_sketch::PlacedSketch,
) -> Result<ConstraintStatusResult, Error> {
    let anchors = unconstrained_projection_anchors(placed);
    let tol = super::sketch::SKETCH_SOLVE_TOL_CM;
    let s = placed
        .geometry()
        .analyze_with_grounded_points(doc.parameters(), &anchors, tol)
        .map_err(|e| Error(e.to_string()))?;
    Ok(ConstraintStatusResult {
        status: oblikovati_sketch::Sketch2D::constraint_status_name(s.status),
        dof: s.degrees_of_freedom as i64,
        variables: s.variables as i64,
        equations: s.equations as i64,
        redundant: s.redundant_equations as i64,
    })
}

fn unconstrained_projection_anchors(
    placed: &oblikovati_sketch::PlacedSketch,
) -> Vec<oblikovati_sketch::SketchPoint2D> {
    let geom_pts = placed
        .geometry_projections()
        .iter()
        .filter(|p| p.ground_constraint.is_none())
        .flat_map(|p| p.points.iter().copied());
    let mut ids: Vec<_> = placed
        .point_projections()
        .iter()
        .map(|b| b.anchor)
        .chain(geom_pts)
        .collect();
    ids.sort_by_key(|id| id.0);
    ids.dedup();
    ids.into_iter()
        .filter_map(|id| placed.geometry().point(id).ok().copied())
        .collect()
}
