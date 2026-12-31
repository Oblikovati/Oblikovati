// SPDX-License-Identifier: GPL-2.0-only
//! The sizes at the pointer that the status line shows for a drawing tool (#4430).

use super::{SketchToolKind, tool_recipe::SketchToolRecipe, tool_steps::picked_sizes};
use crate::sketch::Sketch2D;
use oblikovati_foundation::{Dimension, DomainError, Quantity};
use oblikovati_parameters::ParameterSheet;

/// The status line has this name between the sizes of the fields; no field has it.
pub(super) const STATUS_SIZES: &str = "status";

/// The radius of a circle, whose field has the diameter, or the length and the angle of a line,
/// also when the fields at the pointer are off.
pub(super) fn status_sizes(
    recipe: &SketchToolRecipe,
    sketch: &Sketch2D,
    sheet: &ParameterSheet,
) -> Result<Option<String>, DomainError> {
    let points = recipe.resolve_points(sketch, sheet)?;
    let sizes = picked_sizes(recipe.kind, &points).into_iter();
    let named = sizes.filter_map(|(field, size)| named_size(recipe.kind, field, size));
    let text = |(name, size)| {
        let shown = sheet.units().format_display(size);
        shown.map(|size| format!("{name} {size}"))
    };
    let shown: Result<Vec<String>, _> = named.map(text).collect();
    let shown = shown.map_err(|cause| recipe.refused(&format!("a size with units: {cause}")))?;
    Ok((!shown.is_empty()).then(|| shown.join("  ")))
}

fn named_size(kind: SketchToolKind, field: &str, size: f64) -> Option<(&'static str, Quantity)> {
    match (kind, field) {
        (SketchToolKind::Circle, "primary") => {
            Some(("Radius", Quantity::new(0.5 * size, Dimension::Length)))
        }
        (SketchToolKind::Line, "primary") => {
            Some(("Length", Quantity::new(size, Dimension::Length)))
        }
        // The status line counts the angle from 0 to 360 degrees.
        (SketchToolKind::Line, "angle") => {
            let turn = size.rem_euclid(std::f64::consts::TAU);
            Some(("Angle", Quantity::new(turn, Dimension::Angle)))
        }
        _ => None,
    }
}
