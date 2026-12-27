// SPDX-License-Identifier: GPL-2.0-only
//! The typed radius of the 3-point arc (#4430). The third pick then gives only the side of the arc.

use super::{SketchToolKind, tool_recipe::SketchToolRecipe, tool_steps::side_of};
use crate::{sketch::Sketch2D, tolerances::DIRECTION_TOL};
use oblikovati_command_core::SketchPickCheck;
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;

type Place = [f64; 2];

/// The radius of the arc through both ends and `on_arc`. A place on the line through the ends has
/// no arc; the smallest arc through the ends then gives the radius.
pub(super) fn radius_through(ends: [Place; 2], on_arc: Place) -> f64 {
    let [to_start, to_end] = ends.map(|end| distance(end, on_arc));
    let offset = side_of(ends, on_arc).abs();
    if offset <= DIRECTION_TOL {
        return half_chord(ends);
    }
    to_start * to_end / (2.0 * offset)
}

/// The middle of the arc with the typed radius. `picked` gives the side, and also the short or
/// the long way: the ends are at less than a right angle for a place on the long way.
pub(super) fn middle_at_radius(
    recipe: &SketchToolRecipe,
    ends: [Place; 2],
    (picked, radius): (Place, f64),
) -> Result<Place, DomainError> {
    let half = half_chord(ends);
    if half <= DIRECTION_TOL || radius < half {
        return Err(recipe.refused(&format!(
            "an arc radius of {half} cm or more, got {radius} cm"
        )));
    }
    let side = side_of(ends, picked);
    if side.abs() <= DIRECTION_TOL {
        return Err(recipe.refused(&format!("a point beside the ends, got {picked:?}")));
    }
    Ok(arc_midpoint(ends, picked, radius, half, side))
}

fn arc_midpoint(
    [start, end]: [Place; 2],
    picked: Place,
    radius: f64,
    half: f64,
    side: f64,
) -> Place {
    let from = [0, 1].map(|axis| start[axis] - picked[axis]);
    let to = [0, 1].map(|axis| end[axis] - picked[axis]);
    let center_depth = (radius * radius - half * half).sqrt();
    let height = if from[0] * to[0] + from[1] * to[1] > 0.0 {
        radius + center_depth
    } else {
        radius - center_depth
    };
    let along = [0, 1].map(|axis| (end[axis] - start[axis]) / (2.0 * half));
    let normal = [-along[1], along[0]].map(|part| part * height.copysign(side));
    [0, 1].map(|axis| f64::midpoint(start[axis], end[axis]) + normal[axis])
}

/// What the tool does with the third pick when the user typed the radius; `None` for each other
/// pick.
pub(super) fn check_typed_radius(
    recipe: &SketchToolRecipe,
    sketch: &Sketch2D,
    sheet: &ParameterSheet,
) -> Option<SketchPickCheck> {
    if recipe.kind != SketchToolKind::ThreePointArc || recipe.points.len() != 3 {
        return None;
    }
    let radius = match recipe.optional("secondary", sheet) {
        Ok(typed) => typed?,
        Err(cause) => return Some(refused_radius(Some(cause.to_string()))),
    };
    let points = recipe.resolve_points(sketch, sheet).ok()?;
    Some(evaluate_typed_radius(
        radius,
        [points[0].at, points[1].at],
        points[2].at,
    ))
}

fn evaluate_typed_radius(radius: f64, ends: [[f64; 2]; 2], third: [f64; 2]) -> SketchPickCheck {
    if radius <= 0.0 || radius < half_chord(ends) {
        return refused_radius(None);
    }
    if side_of(ends, third).abs() > DIRECTION_TOL {
        SketchPickCheck::Fits
    } else {
        SketchPickCheck::StepsBack
    }
}

fn refused_radius(reason: Option<String>) -> SketchPickCheck {
    SketchPickCheck::Refused {
        field: Some("secondary"),
        reason,
    }
}

fn half_chord([start, end]: [Place; 2]) -> f64 {
    distance(start, end) / 2.0
}

fn distance(a: Place, b: Place) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}
