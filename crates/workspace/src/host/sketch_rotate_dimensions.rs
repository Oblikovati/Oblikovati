// SPDX-License-Identifier: GPL-2.0-only
//! The dimensions that a rotation of sketch geometry changes (#4430). They get the measured value,
//! as with Move, when the policy of the user permits it.

use super::sketch_drag_policy::{compute_dimension_updates, eligible_dimension_candidates};
use oblikovati_api::types::{
    SKETCH_MOVE_DIMENSION_NEVER, SKETCH_MOVE_DIMENSION_PROMPT, SketchMoveDimensionPolicy,
};
use oblikovati_foundation::DomainError;
use oblikovati_part::PartDocument;
use oblikovati_sketch::{Sketch2D, SketchToolSlice};

/// tol:metric - a dimension with this relative change still has its value, because the rotation
/// calculates the positions with sine and cosine.
const SAME_VALUE: f64 = 1.0e-9;

/// The new expressions of the driving dimensions that do not fit `turned`, by parameter name.
///
/// # Errors
/// Refuses the rotation when the policy keeps one of these dimensions.
pub(crate) fn turned_dimension_updates(
    part: &PartDocument,
    turned: &Sketch2D,
    entities: &[u64],
    policy: &SketchMoveDimensionPolicy,
) -> Result<Vec<(String, String)>, DomainError> {
    let points = turned.entity_points(entities);
    let mut changed = turned.driving_dimensions_touching(&points);
    changed.retain(|row| is_changed(part, turned, *row));
    // A command line has no question, thus the solver decides there.
    if changed.is_empty() || *policy == SKETCH_MOVE_DIMENSION_PROMPT {
        return Ok(Vec::new());
    }
    let free = eligible_dimension_candidates(part, turned, &points, policy);
    if *policy == SKETCH_MOVE_DIMENSION_NEVER || changed.iter().any(|row| !free.contains(row)) {
        return Err(SketchToolSlice::held_rotation(entities));
    }
    measured_values(part, turned, &changed)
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
