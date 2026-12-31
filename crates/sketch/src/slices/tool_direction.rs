// SPDX-License-Identifier: GPL-2.0-only
//! The typed length and angle of a tool that takes a direction with its second pick (#4430).

use super::{
    tool_cartesian::{aim_by_distances, end_at_marks, is_cartesian, marked_distances},
    tool_recipe::{SketchToolRecipe, ToolPoint, typed_parts},
    tool_steps::aimed_share,
};
use crate::{sketch::Sketch2D, tolerances::DIRECTION_TOL};
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;

/// The typed sizes replace what the pointer gives for the second point.
pub(super) fn aim_second_point(
    recipe: &SketchToolRecipe,
    points: &mut [ToolPoint],
    sheet: &ParameterSheet,
) -> Result<(), DomainError> {
    match is_cartesian(recipe) {
        true => aim_by_distances(recipe, points, sheet),
        false => aim_by_direction(recipe, points, sheet),
    }
}

fn aim_by_direction(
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
    let typed = [length, recipe.optional("angle", sheet)?];
    if typed != [None, None] {
        *end = ToolPoint::exact(typed_end(recipe, [start.at, end.at], typed)?);
    }
    Ok(())
}

impl SketchToolRecipe {
    /// The end of a line with the sizes that the user typed for it; `None` when it has none.
    pub(super) fn resolve_typed_end(
        &self,
        raw: &str,
        before: Option<[f64; 2]>,
        sketch: &Sketch2D,
        sheet: &ParameterSheet,
    ) -> Result<Option<ToolPoint>, DomainError> {
        if let Some((toward, typed)) = marked_distances(raw) {
            let picked = self.resolve_point(toward, before, sketch, sheet)?;
            let ends = [before.unwrap_or_default(), picked.at];
            return end_at_marks(self, ends, typed, sheet).map(Some);
        }
        let (toward, typed) = typed_parts(raw);
        if toward == raw {
            return Ok(None);
        }
        let picked = self.resolve_point(toward, before, sketch, sheet)?;
        self.at_typed_sizes(picked, before, typed, sheet).map(Some)
    }
}

/// The end of a line with the typed length and the typed angle; the picked end gives the others.
pub(super) fn typed_end(
    recipe: &SketchToolRecipe,
    ends: [[f64; 2]; 2],
    [length, angle]: [Option<f64>; 2],
) -> Result<[f64; 2], DomainError> {
    match (angle, length) {
        (None, None) => Ok(ends[1]),
        (None, Some(length)) => recipe.at_length(ends[0], ends[1], length),
        (Some(angle), length) => at_angle(recipe, ends, (angle, length)),
    }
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
