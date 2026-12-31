// SPDX-License-Identifier: GPL-2.0-only
//! The dimensions that a rotation or a scale of sketch geometry changes (#4430). They get the measured value,
//! as with Move, when the policy of the user permits it.

use super::sketch_drag_policy::{compute_dimension_updates, eligible_dimension_candidates};
use crate::workspace_sketch_commit::{PanelValues, sketch_error};
use oblikovati_api::{
    types::{SKETCH_MOVE_DIMENSION_NEVER, SKETCH_MOVE_DIMENSION_PROMPT, SketchMoveDimensionPolicy},
    wire::AddDimensionArgs,
};
use oblikovati_foundation::DomainError;
use oblikovati_part::PartDocument;
use oblikovati_sketch::{
    DocumentSketchId, Sketch2D, SketchToolKind, SketchToolSlice, SketchWireSession,
};

/// tol:metric - a dimension with this relative change still has its value, because the rotation
/// calculates the positions with sine and cosine.
const SAME_VALUE: f64 = 1.0e-9;

/// Rotate or scale, and give the dimensions their new values before the solver sees the new geometry;
/// otherwise it turns the geometry back.
///
/// # Errors
/// Refuses a rotation when the policy keeps a dimension that it changes.
pub(crate) fn turn(
    part: &mut PartDocument,
    sketch: DocumentSketchId,
    (tool, values, session): (SketchToolSlice, &PanelValues, &SketchWireSession),
    policy: &SketchMoveDimensionPolicy,
) -> Result<(Vec<u64>, Vec<AddDimensionArgs>), DomainError> {
    let placed = part.sketches().get(sketch).map_err(sketch_error)?;
    let mut turned = placed.geometry().clone();
    let made = part.edit_sketches_and_parameters(|_, parameters, ids, _| {
        let session = Some((session, sketch.0));
        tool.edit_sketch(values, &mut turned, parameters, ids, session)
    })?;
    for (name, expression) in
        turned_dimension_updates(part, &turned, (&made.0, tool.kind()), policy)?
    {
        part.set_parameter_expression(&name, &expression)?;
    }
    part.replace_sketch_geometry(sketch, turned)?;
    Ok(made)
}

/// The new expressions of the driving dimensions that do not fit `turned`, by parameter name.
///
/// Scale keeps the dimensions that the policy keeps, and the solver finds the result (scale-14).
///
/// # Errors
/// Refuses a rotation when the policy keeps one of these dimensions.
fn turned_dimension_updates(
    part: &PartDocument,
    turned: &Sketch2D,
    (entities, kind): (&[u64], SketchToolKind),
    policy: &SketchMoveDimensionPolicy,
) -> Result<Vec<(String, String)>, DomainError> {
    let mut changed = changed_dimensions(part, turned, entities);
    // A command line has no question, thus the solver decides there.
    if changed.is_empty() || *policy == SKETCH_MOVE_DIMENSION_PROMPT {
        return Ok(Vec::new());
    }
    let is_free = |row: &_| is_relaxed(part, turned, (entities, *row), policy);
    if kind == SketchToolKind::Scale {
        changed.retain(is_free);
    }
    if !changed.iter().all(is_free) {
        return Err(SketchToolSlice::held_rotation(entities));
    }
    measured_values(part, turned, &changed)
}

/// The driving dimensions at `entities` that do not fit `turned`: place, relation, parameter.
pub(super) fn changed_dimensions(
    part: &PartDocument,
    turned: &Sketch2D,
    entities: &[u64],
) -> Vec<(usize, u64, u64)> {
    let points = turned.entity_points(entities);
    let mut changed = turned.driving_dimensions_touching(&points);
    changed.retain(|row| is_changed(part, turned, *row));
    changed
}

/// The policy lets this dimension have a new value.
pub(super) fn is_relaxed(
    part: &PartDocument,
    turned: &Sketch2D,
    (entities, row): (&[u64], (usize, u64, u64)),
    policy: &SketchMoveDimensionPolicy,
) -> bool {
    let is_kept = [SKETCH_MOVE_DIMENSION_NEVER, SKETCH_MOVE_DIMENSION_PROMPT].contains(policy);
    let points = turned.entity_points(entities);
    !is_kept && eligible_dimension_candidates(part, turned, &points, policy).contains(&row)
}

fn measured_values(
    part: &PartDocument,
    turned: &Sketch2D,
    changed: &[(usize, u64, u64)],
) -> Result<Vec<(String, String)>, DomainError> {
    let updates = compute_dimension_updates(part, turned, changed, false);
    let (_, updates, _) = updates.map_err(refused_value)?;
    Ok(updates)
}

fn refused_value(cause: oblikovati_api::Error) -> DomainError {
    crate::workspace_tool_commit::domain_err("dimensions of the rotation", cause.0)
}

fn is_changed(
    part: &PartDocument,
    turned: &Sketch2D,
    (_, row, parameter): (usize, u64, u64),
) -> bool {
    let state = part.parameters().get(parameter);
    let value = state.and_then(|state| state.current_value());
    let measured = turned.measure_dimension_raw(row).ok();
    value.zip(measured).is_some_and(|(value, (measured, _))| {
        (value.value - measured).abs() > SAME_VALUE * measured.abs().max(1.0)
    })
}
