// SPDX-License-Identifier: GPL-2.0-only
//! The typed radius of the 3-point arc and of the center arc of a 3-point slot (#4430). The third
//! pick then gives only the side of the arc. The picks that a tangent arc cannot use are here too.

use super::{
    SketchToolKind,
    tool_fields::CENTER_ARC_SIZE,
    tool_recipe::{SketchToolRecipe, ToolPoint},
    tool_steps::side_of,
};
use crate::{
    sketch::{Sketch2D, SketchPointInput, can_commit_tangent_arc, has_tangent_arc_start},
    tolerances::DIRECTION_TOL,
};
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

/// The center of the circle through three places that are not on one line.
pub(super) fn center_through([start, end]: [Place; 2], on_arc: Place) -> Place {
    let [bx, by] = [end[0] - start[0], end[1] - start[1]];
    let [cx, cy] = [on_arc[0] - start[0], on_arc[1] - start[1]];
    let (b, c) = (bx * bx + by * by, cx * cx + cy * cy);
    let double_area = 2.0 * (bx * cy - by * cx);
    [
        start[0] + (cy * b - by * c) / double_area,
        start[1] + (bx * c - cx * b) / double_area,
    ]
}

/// The typed radius moves the third pick of a 3-point slot to the middle of its center arc.
pub(super) fn bend_center_arc(
    recipe: &SketchToolRecipe,
    points: &mut [ToolPoint],
    sheet: &ParameterSheet,
) -> Result<(), DomainError> {
    let [start, end, picked, ..] = points else {
        return Ok(());
    };
    if recipe.kind != SketchToolKind::ArcSlot {
        return Ok(());
    }
    let Some(radius) = recipe.optional(CENTER_ARC_SIZE, sheet)? else {
        return Ok(());
    };
    let ends = [start.at, end.at];
    let picked_side = beside_chord(ends, picked.at, radius);
    *picked = ToolPoint::exact(middle_at_radius(recipe, ends, (picked_side, radius))?);
    Ok(())
}

/// A pick with a side. The pointer stays on an end while the user types all sizes of a slot; the
/// long arc on the right of the chord is then the result (slot-arc-15, slot-arc-17).
fn beside_chord(ends: [Place; 2], picked: Place, radius: f64) -> Place {
    let half = half_chord(ends);
    if side_of(ends, picked).abs() > DIRECTION_TOL || half <= DIRECTION_TOL {
        return picked;
    }
    let [start, end] = ends;
    let right = [end[1] - start[1], start[0] - end[0]].map(|part| part / (2.0 * half));
    [0, 1].map(|axis| f64::midpoint(start[axis], end[axis]) + 2.0 * radius * right[axis])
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
    let field = radius_field(recipe.kind).filter(|_| recipe.points.len() == 3)?;
    let radius = match recipe.optional(field, sheet) {
        Ok(typed) => typed?,
        Err(cause) => return Some(refused_radius(field, Some(cause.to_string()))),
    };
    let points = picks_without(recipe, field)
        .resolve_points(sketch, sheet)
        .ok()?;
    let ends = [points[0].at, points[1].at];
    if radius <= 0.0 || radius < half_chord(ends) {
        return Some(refused_radius(field, None));
    }
    Some(check_side(recipe.kind, ends, points[2].at))
}

/// The field with the radius of an arc through three picks.
fn radius_field(kind: SketchToolKind) -> Option<&'static str> {
    match kind {
        SketchToolKind::ThreePointArc => Some("secondary"),
        SketchToolKind::ArcSlot => Some(CENTER_ARC_SIZE),
        _ => None,
    }
}

/// The recipe with an empty radius, thus a wrong radius does not hide the places of the picks.
fn picks_without(recipe: &SketchToolRecipe, field: &str) -> SketchToolRecipe {
    let mut picks = recipe.clone();
    picks.fields.remove(field);
    picks
}

/// A slot has a side for each pick; the arc needs a new end without one.
fn check_side(kind: SketchToolKind, ends: [Place; 2], third: Place) -> SketchPickCheck {
    let has_side = side_of(ends, third).abs() > DIRECTION_TOL;
    if has_side || kind == SketchToolKind::ArcSlot {
        SketchPickCheck::Fits
    } else {
        SketchPickCheck::StepsBack
    }
}

fn refused_radius(field: &'static str, reason: Option<String>) -> SketchPickCheck {
    SketchPickCheck::Refused {
        field: Some(field),
        reason,
    }
}

fn half_chord([start, end]: [Place; 2]) -> f64 {
    distance(start, end) / 2.0
}

pub(super) fn distance(a: Place, b: Place) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

pub(super) fn polar(center: Place, radius: f64, angle: f64) -> Place {
    [
        center[0] + radius * angle.cos(),
        center[1] + radius * angle.sin(),
    ]
}

/// True when a `TangentArc` pick is not a valid curve endpoint (step 0) or cannot form a valid
/// tangent continuation arc (step 1).
pub(super) fn invalid_tangent_arc_pick(
    after: &SketchToolRecipe,
    sketch: &Sketch2D,
    sheet: &ParameterSheet,
) -> bool {
    if after.kind != SketchToolKind::TangentArc {
        return false;
    }
    let Ok(points) = after.resolve_points(sketch, sheet) else {
        return true;
    };
    !valid_tangent_arc_points(sketch, &points)
}

fn valid_tangent_arc_points(sketch: &Sketch2D, points: &[ToolPoint]) -> bool {
    match points {
        [first] => first
            .owned
            .is_some_and(|start| has_tangent_arc_start(sketch, start)),
        [first, second] => first.owned.is_some_and(|start| {
            let end = second
                .owned
                .map_or(SketchPointInput::New(second.at), SketchPointInput::Owned);
            can_commit_tangent_arc(sketch, start, end)
        }),
        _ => true,
    }
}
