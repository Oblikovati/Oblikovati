// SPDX-License-Identifier: GPL-2.0-only
//! The typed length and angle of a tool that takes a direction with its second pick (#4430).

use super::{
    tool_recipe::{SketchToolRecipe, ToolPoint},
    tool_steps::aimed_share,
};
use crate::tolerances::DIRECTION_TOL;
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;

/// The typed length and angle replace what the pointer gives for the second point.
pub(super) fn aim_second_point(
    recipe: &SketchToolRecipe,
    points: &mut [ToolPoint],
    sheet: &ParameterSheet,
) -> Result<(), DomainError> {
    let Some(share) = aimed_share(recipe.kind) else {
        return Ok(());
    };
    let [start, end, ..] = points else {
        return Ok(());
    };
    let length = recipe.optional("primary", sheet)?.map(|full| full * share);
    let at = match (recipe.optional("angle", sheet)?, length) {
        (None, None) => return Ok(()),
        (None, Some(length)) => recipe.at_length(start.at, end.at, length)?,
        (Some(angle), length) => at_angle(recipe, [start.at, end.at], (angle, length))?,
    };
    *end = ToolPoint::exact(at);
    Ok(())
}

/// The point at the typed angle. Without a typed length, the pointer gives the distance.
fn at_angle(
    recipe: &SketchToolRecipe,
    [start, picked]: [[f64; 2]; 2],
    (angle, length): (f64, Option<f64>),
) -> Result<[f64; 2], DomainError> {
    let direction = [angle.cos(), angle.sin()];
    let along = |axis: usize| (picked[axis] - start[axis]) * direction[axis];
    let length = length.unwrap_or_else(|| (along(0) + along(1)).abs());
    if length <= DIRECTION_TOL {
        return Err(recipe.refused(&format!("a length more than zero, got {length}")));
    }
    Ok([
        start[0] + direction[0] * length,
        start[1] + direction[1] * length,
    ])
}
