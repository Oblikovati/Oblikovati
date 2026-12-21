// SPDX-License-Identifier: GPL-2.0-only
//! Transactional commit for REPL `SketchConstraintSlice` commands (`#4307`).
//! Detects duplicate and over-constraining relations and rolls back on failure.

use crate::{types::WorkspaceError, workspace_state::WorkspaceState};
use oblikovati_api::wire::{
    AddConstraintArgs, AddDimensionArgs, ConstraintStatusResult, METHOD_SKETCH_ADD_CONSTRAINT,
    METHOD_SKETCH_ADD_DIMENSION, METHOD_SKETCH_CONSTRAINT_STATUS, SketchArgs,
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::Sketch2D;
use std::collections::BTreeMap;

pub(crate) fn sketch_constraint_wire_kind(command_id: &str) -> Option<&'static str> {
    match command_id {
        "Sketch.Coincident" => Some("coincident"),
        "Sketch.Collinear" => Some("collinear"),
        "Sketch.Concentric" => Some("concentric"),
        "Sketch.Equal" => Some("equal"),
        "Sketch.Fix" => Some("fix"),
        "Sketch.Horizontal" => Some("horizontal"),
        "Sketch.Vertical" => Some("vertical"),
        "Sketch.Parallel" => Some("parallel"),
        "Sketch.Perpendicular" => Some("perpendicular"),
        "Sketch.Tangent" => Some("tangent"),
        "Sketch.Symmetric" => Some("symmetric"),
        "Sketch.Smooth" => Some("smooth"),
        "Sketch.Dimension" => Some("dimension"),
        _ => None,
    }
}

pub(crate) fn commit_sketch_constraint_repl_tool(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    wire_kind: &str,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    let sketch_index = active_sketch_index(state, doc_id)?;
    let entities = resolve_target_entities(state, doc_id, sketch_index, values)?;
    if wire_kind == "dimension" {
        return commit_repl_dimension(state, doc_id, sketch_index, entities, values);
    }
    commit_repl_geometric_constraint(state, doc_id, sketch_index, wire_kind, entities)
}

fn commit_repl_geometric_constraint(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    sketch_index: i64,
    wire_kind: &str,
    entities: Vec<u64>,
) -> Result<String, WorkspaceError> {
    if has_duplicate_constraint(state, doc_id, sketch_index, wire_kind, &entities)? {
        return Err(WorkspaceError::Invalid(format!(
            "sketch constraint {wire_kind:?} on entities {entities:?}: already exists"
        )));
    }
    let before = redundant_count(state, sketch_index);
    let args = AddConstraintArgs {
        sketch_index,
        kind: wire_kind.to_owned(),
        entities: Some(entities),
        ..Default::default()
    };
    dispatch_sketch_json(state, METHOD_SKETCH_ADD_CONSTRAINT, &args)?;
    check_overconstrained_or_rollback(state, doc_id, sketch_index, before, wire_kind)?;
    Ok(format!("Added {wire_kind} constraint"))
}

fn commit_repl_dimension(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    sketch_index: i64,
    entities: Vec<u64>,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    let before = redundant_count(state, sketch_index);
    let expression = dimension_expression(values);
    let args = AddDimensionArgs {
        sketch_index,
        kind: "distance".into(),
        entities: Some(entities),
        expression,
        ..Default::default()
    };
    dispatch_sketch_json(state, METHOD_SKETCH_ADD_DIMENSION, &args)?;
    check_overconstrained_or_rollback(state, doc_id, sketch_index, before, "dimension")?;
    Ok("Added sketch dimension".into())
}

fn check_overconstrained_or_rollback(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    sketch_index: i64,
    before: i64,
    kind: &str,
) -> Result<(), WorkspaceError> {
    if redundant_count(state, sketch_index) > before {
        state.undo(doc_id)?;
        return Err(WorkspaceError::Invalid(format!(
            "sketch {kind:?} on sketch {sketch_index}: over-constrains sketch"
        )));
    }
    Ok(())
}

fn has_duplicate_constraint(
    state: &WorkspaceState,
    doc_id: DocumentId,
    sketch_index: i64,
    wire_kind: &str,
    entities: &[u64],
) -> Result<bool, WorkspaceError> {
    let geom = sketch_geometry(state, doc_id, sketch_index)?;
    let expanded = crate::workspace_sketch_queries::expand_entity_ids(geom, entities);
    let touching = geom.geometric_constraints_touching(&expanded);
    Ok(touching
        .iter()
        .any(|(_, _, kind, _)| kind.eq_ignore_ascii_case(wire_kind)))
}

fn active_sketch_index(state: &WorkspaceState, doc_id: DocumentId) -> Result<i64, WorkspaceError> {
    let part = state.require_part(doc_id)?;
    let count = part.document().sketches().sketches().len();
    if count == 0 {
        return Err(WorkspaceError::Invalid(
            "sketch constraint: expected at least one sketch in the active part".into(),
        ));
    }
    Ok((count - 1) as i64)
}

fn sketch_geometry(
    state: &WorkspaceState,
    doc_id: DocumentId,
    sketch_index: i64,
) -> Result<&Sketch2D, WorkspaceError> {
    let part = state.require_part(doc_id)?;
    let idx = usize::try_from(sketch_index).map_err(|_| {
        WorkspaceError::Invalid(format!(
            "sketch index {sketch_index}: expected a non-negative sketch index"
        ))
    })?;
    part.document()
        .sketches()
        .sketches()
        .get(idx)
        .map(|s| s.geometry())
        .ok_or_else(|| {
            WorkspaceError::Invalid(format!(
                "sketch index {sketch_index}: expected an existing sketch"
            ))
        })
}

fn resolve_target_entities(
    state: &WorkspaceState,
    doc_id: DocumentId,
    sketch_index: i64,
    values: &BTreeMap<String, PanelValue>,
) -> Result<Vec<u64>, WorkspaceError> {
    let mut ids = parse_selection_ids(values.get("entities"));
    if ids.is_empty() {
        let geom = sketch_geometry(state, doc_id, sketch_index)?;
        ids = default_curve_ids(geom);
    }
    if ids.is_empty() {
        return Err(WorkspaceError::Invalid(
            "sketch constraint entities []: expected at least one sketch entity ID".into(),
        ));
    }
    Ok(ids)
}

fn parse_selection_ids(value: Option<&PanelValue>) -> Vec<u64> {
    let Some(PanelValue::Selection(items)) = value else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| item.trim().parse::<u64>().ok())
        .collect()
}

fn default_curve_ids(geom: &Sketch2D) -> Vec<u64> {
    if let Some(line) = geom.lines().first() {
        return vec![line.id.0];
    }
    if let Some(circle) = geom.circles().first() {
        return vec![circle.id.0];
    }
    geom.points()
        .first()
        .map(|p| vec![p.id.0])
        .unwrap_or_default()
}

fn dimension_expression(values: &BTreeMap<String, PanelValue>) -> String {
    for key in ["value", "expression"] {
        if let Some(PanelValue::Expression(expr) | PanelValue::Text(expr)) = values.get(key)
            && !expr.trim().is_empty()
        {
            return expr.clone();
        }
    }
    "10 mm".into()
}

fn redundant_count(state: &mut WorkspaceState, sketch_index: i64) -> i64 {
    let Ok(req) = serde_json::to_vec(&SketchArgs { sketch_index }) else {
        return 0;
    };
    let Some(Ok(raw)) =
        crate::host::sketch::try_dispatch(state, METHOD_SKETCH_CONSTRAINT_STATUS, &req)
    else {
        return 0;
    };
    serde_json::from_slice::<ConstraintStatusResult>(&raw).map_or(0, |status| status.redundant)
}

fn dispatch_sketch_json<Req: serde::Serialize>(
    state: &mut WorkspaceState,
    method: &str,
    req: &Req,
) -> Result<(), WorkspaceError> {
    let bytes = serde_json::to_vec(req).map_err(|e| WorkspaceError::Codec(e.to_string()))?;
    match crate::host::sketch::try_dispatch(state, method, &bytes) {
        Some(Ok(_)) => Ok(()),
        Some(Err(err)) => Err(WorkspaceError::Invalid(err.0)),
        None => Err(WorkspaceError::Invalid(format!(
            "sketch method {method:?}: expected a registered sketch wire handler"
        ))),
    }
}
