// SPDX-License-Identifier: GPL-2.0-only
//! The sizes of each step of a drawing tool (#4430): the fields that a step shows, the size that
//! the pointer gives, and the sizes that no shape can have.

use super::{
    SketchToolKind,
    tool_arc::{check_typed_radius, radius_through},
    tool_eval::draws_shape,
    tool_fields::{ToolField, fields_for},
    tool_place::placement,
    tool_recipe::{SketchToolRecipe, ToolPoint},
    tool_request::uses_contract,
};
use crate::{sketch::Sketch2D, tolerances::DIRECTION_TOL};
use oblikovati_command_core::SketchPickCheck;
use oblikovati_foundation::{Dimension, DomainError, Quantity};
use oblikovati_parameters::ParameterSheet;

/// The part of the full length that is between the first two picks, for a tool that has a length
/// and an angle for its second pick.
pub(super) fn aimed_share(kind: SketchToolKind) -> Option<f64> {
    use SketchToolKind as K;
    match kind {
        K::MidpointLine | K::ThreePointCenterRectangle => Some(0.5),
        K::ThreePointRectangle
        | K::ThreePointArc
        | K::StraightSlot
        | K::SlotOverall
        | K::SlotCenterPoint => Some(1.0),
        _ => None,
    }
}

/// The number of picks before the pick that gives the width, or the radius of an arc.
fn picks_before_width(kind: SketchToolKind) -> Option<usize> {
    use SketchToolKind as K;
    match kind {
        K::ThreePointRectangle
        | K::ThreePointCenterRectangle
        | K::ThreePointArc
        | K::StraightSlot
        | K::SlotOverall
        | K::SlotCenterPoint => Some(2),
        K::ArcSlot | K::SlotCenterPointArc => Some(3),
        _ => None,
    }
}

/// True when a typed width replaces the last pick of the tool. An arc with a typed radius still
/// needs a pick for its side.
pub(super) fn has_typed_width(recipe: &SketchToolRecipe) -> bool {
    let needs_side = recipe.kind == SketchToolKind::ThreePointArc;
    !needs_side && picks_before_width(recipe.kind).is_some() && !recipe.text("secondary").is_empty()
}

/// The fields for the next pick. A tool with a width step first asks for the length and the angle.
pub(super) fn step_fields(recipe: &SketchToolRecipe) -> impl Iterator<Item = &'static ToolField> {
    let width_step = picks_before_width(recipe.kind).map(|before| recipe.points.len() >= before);
    let is_shown = move |field: &&ToolField| {
        width_step.is_none_or(|is_width| is_width == (field.id == "secondary"))
    };
    fields_for(recipe.kind).iter().filter(is_shown)
}

/// The sizes that the picks give, with the field of each size. The last pick can be the pointer.
pub(super) fn picked_sizes(kind: SketchToolKind, points: &[ToolPoint]) -> Vec<(&'static str, f64)> {
    use SketchToolKind as K;
    // Each segment of a line chain has its own sizes.
    let first = match kind {
        K::Line => points.len().saturating_sub(2),
        _ => 0,
    };
    let [start, end, ..] = &points[first..] else {
        return Vec::new();
    };
    let offset = [end.at[0] - start.at[0], end.at[1] - start.at[1]];
    let reach = offset[0].hypot(offset[1]);
    let sides = |share: f64| {
        let [width, height] = offset.map(|side| side.abs() * share);
        vec![("primary", width), ("secondary", height)]
    };
    match (kind, aimed_share(kind)) {
        (K::Rectangle, _) => sides(1.0),
        (K::CenterRectangle, _) => sides(2.0),
        (K::Circle | K::Polygon | K::Ellipse, _) => vec![("primary", reach)],
        (K::Line, _) => vec![("primary", reach), ("angle", offset[1].atan2(offset[0]))],
        (K::ThreePointArc, _) if points.len() > 2 => {
            vec![(
                "secondary",
                radius_through([start.at, end.at], points[2].at),
            )]
        }
        (_, Some(share)) => match points.get(2) {
            Some(side) => vec![("secondary", width_at(kind, [start.at, end.at], side.at))],
            None => vec![
                ("primary", reach / share),
                ("angle", offset[1].atan2(offset[0])),
            ],
        },
        _ => Vec::new(),
    }
}

/// The full width of a shape that has its axis on `line` and its side at `side`.
pub(super) fn width_at(kind: SketchToolKind, line: [[f64; 2]; 2], side: [f64; 2]) -> f64 {
    let offset = side_of(line, side).abs();
    match kind {
        // The two picks are on one edge of this rectangle, not on its axis.
        SketchToolKind::ThreePointRectangle => offset,
        _ => 2.0 * offset,
    }
}

/// The distance of `point` from the line; positive on the left side.
pub(super) fn side_of([a, b]: [[f64; 2]; 2], point: [f64; 2]) -> f64 {
    let along = [b[0] - a[0], b[1] - a[1]];
    let offset = [point[0] - a[0], point[1] - a[1]];
    let length = along[0].hypot(along[1]);
    if length <= DIRECTION_TOL {
        return 0.0;
    }
    (along[0] * offset[1] - along[1] * offset[0]) / length
}

/// Look at the pick before the tool takes it. `before` has the typed values; `after` also has
/// the pick.
pub(super) fn check_pick(
    before: &SketchToolRecipe,
    after: &SketchToolRecipe,
    sketch: &Sketch2D,
    sheet: &ParameterSheet,
) -> SketchPickCheck {
    if let Some(check) = check_typed_radius(after, sketch, sheet) {
        return check;
    }
    if repeats_curve(before, after) || has_no_circle(after, sketch, sheet) {
        return SketchPickCheck::Refused {
            field: None,
            reason: None,
        };
    }
    check_sizes(before, after, sketch, sheet)
}

/// True when the pick is a curve that the tool has already, and the tool needs different curves.
fn repeats_curve(before: &SketchToolRecipe, after: &SketchToolRecipe) -> bool {
    use SketchToolKind as K;
    let needs_different = matches!(
        after.kind,
        K::TangentCircle | K::Fillet | K::Chamfer | K::BridgeCurve
    );
    let [taken, picked] = [&before.entities, &after.entities];
    let is_new = picked.len() > taken.len();
    // The part after "@" is the place of the click on the curve.
    let curve = |pick: &String| pick.split('@').next().map(str::to_owned);
    let newest = picked.last().and_then(curve);
    needs_different && is_new && taken.iter().any(|pick| curve(pick) == newest)
}

/// True when no circle goes through the picks of a tool with three points on its curve.
fn has_no_circle(recipe: &SketchToolRecipe, sketch: &Sketch2D, sheet: &ParameterSheet) -> bool {
    use SketchToolKind as K;
    if !matches!(recipe.kind, K::ThreePointArc | K::ThreePointCircle) {
        return false;
    }
    let Ok(points) = recipe.resolve_points(sketch, sheet) else {
        return false;
    };
    match points.as_slice() {
        [first, second] => {
            let [x, y] = [0, 1].map(|axis| second.at[axis] - first.at[axis]);
            x.hypot(y) <= DIRECTION_TOL
        }
        [_, _, _] => placement(recipe, points, sheet).is_err(),
        _ => false,
    }
}

fn check_sizes(
    before: &SketchToolRecipe,
    after: &SketchToolRecipe,
    sketch: &Sketch2D,
    sheet: &ParameterSheet,
) -> SketchPickCheck {
    if before.points.is_empty() || uses_contract(before.kind) || !draws_shape(before) {
        return SketchPickCheck::Fits;
    }
    if !sizes_have_steps(before.kind) {
        return SketchPickCheck::Fits;
    }
    let typed = check_typed_sizes(before, sheet);
    if typed != SketchPickCheck::Fits {
        return typed;
    }
    let refused = |reason| SketchPickCheck::Refused {
        field: None,
        reason,
    };
    match after.resolve_points(sketch, sheet) {
        Err(cause) => refused(Some(cause.to_string())),
        // The second click of a double-click ends the chain at its last corner.
        Ok(points) if has_zero_size(before, &points) && !before.chain.is_empty() => {
            SketchPickCheck::DrawsNothing
        }
        Ok(points) if has_zero_size(before, &points) => refused(None),
        Ok(_) => SketchPickCheck::Fits,
    }
}

/// The tools of which each size is in a field, or comes from the pointer.
fn sizes_have_steps(kind: SketchToolKind) -> bool {
    use SketchToolKind as K;
    let one_step = matches!(
        kind,
        K::Rectangle | K::CenterRectangle | K::Circle | K::Polygon | K::Ellipse | K::Line
    );
    one_step || aimed_share(kind).is_some() || picks_before_width(kind).is_some()
}

fn check_typed_sizes(recipe: &SketchToolRecipe, sheet: &ParameterSheet) -> SketchPickCheck {
    let is_rectangle = matches!(
        recipe.kind,
        SketchToolKind::Rectangle | SketchToolKind::CenterRectangle
    );
    let mut draws_nothing = false;
    for field in step_fields(recipe) {
        let refused = |reason| SketchPickCheck::Refused {
            field: Some(field.id),
            reason,
        };
        let is_length = field.dimension == Dimension::Length;
        match recipe.optional(field.id, sheet) {
            Err(cause) if is_length || field.dimension == Dimension::Angle => {
                return refused(Some(cause.to_string()));
            }
            Ok(Some(size)) if is_length && size == 0.0 && is_rectangle => draws_nothing = true,
            Ok(Some(size)) if is_length && size <= 0.0 => return refused(None),
            _ => {}
        }
    }
    match draws_nothing {
        true => SketchPickCheck::DrawsNothing,
        false => SketchPickCheck::Fits,
    }
}

/// A size of zero that comes from the pointer; a typed size does not come from it.
fn has_zero_size(recipe: &SketchToolRecipe, points: &[ToolPoint]) -> bool {
    // The scenario slot-center-to-center-15 clicks one place two times and gets the width step.
    if recipe.kind == SketchToolKind::StraightSlot && points.len() == 2 {
        return false;
    }
    let sizes = picked_sizes(recipe.kind, points).into_iter();
    let mut lengths = sizes.filter(|(id, _)| *id != "angle" && recipe.text(id).is_empty());
    lengths.any(|(_, size)| size <= DIRECTION_TOL)
}

/// The sizes at the pointer as the panel shows them, for the fields that are empty.
pub(super) fn shown_sizes(
    recipe: &SketchToolRecipe,
    sketch: &Sketch2D,
    sheet: &ParameterSheet,
) -> Result<Vec<(&'static str, String)>, DomainError> {
    let points = recipe.resolve_points(sketch, sheet)?;
    let sizes = picked_sizes(recipe.kind, &points).into_iter();
    let show = |(id, size): (&'static str, f64)| {
        let field = fields_for(recipe.kind)
            .iter()
            .find(|field| field.id == id)?;
        let shown = sheet
            .units()
            .format_display(Quantity::new(size, field.dimension));
        Some(shown.map(|text| (id, text)))
    };
    let shown: Result<Vec<_>, _> = sizes.filter_map(show).collect();
    shown.map_err(|cause| recipe.refused(&format!("a size with units: {cause}")))
}
