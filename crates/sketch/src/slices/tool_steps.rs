// SPDX-License-Identifier: GPL-2.0-only
//! The sizes of each step of a drawing tool (#4430): the fields that a step shows, the size that
//! the pointer gives, and the sizes that no shape can have.

use super::{
    SketchToolKind,
    offset_shape::{check_offset, pointed_distance},
    offset_stage::{self, takes_source},
    tool_arc::{center_through, check_typed_radius, distance, radius_through},
    tool_cartesian::{DISTANCES, is_cartesian, is_in_mode, sizes_in_mode},
    tool_eval::draws_shape,
    tool_fields::{CENTER_ARC_SIZE, ToolField, fields_for, picks_for, typed_shape},
    tool_place::placement,
    tool_recipe::{SketchToolRecipe, ToolPoint},
    tool_request::uses_contract,
};
use crate::{
    sketch::{
        Sketch2D, SketchEntityId, SketchPointInput, can_commit_tangent_arc, has_tangent_arc_start,
    },
    tolerances::DIRECTION_TOL,
};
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
        | K::CenterPointArc
        | K::StraightSlot
        | K::SlotOverall
        | K::SlotCenterPoint
        | K::ArcSlot
        | K::SlotCenterPointArc => Some(1.0),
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
        | K::CenterPointArc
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
    let needs_side = matches!(
        recipe.kind,
        SketchToolKind::ThreePointArc | SketchToolKind::CenterPointArc
    );
    !needs_side && picks_before_width(recipe.kind).is_some() && !recipe.text("secondary").is_empty()
}

/// The fields for the next pick. A tool with a width step first asks for the length and the angle;
/// an arc slot asks for the size of its center arc between them.
pub(super) fn step_fields(recipe: &SketchToolRecipe) -> impl Iterator<Item = &'static ToolField> {
    let kind = recipe.kind;
    let picks = recipe.points.len();
    // The distance has no meaning before Offset has its source.
    let waits_for_source = takes_source(recipe);
    let is_shown = move |field: &&ToolField| !waits_for_source && is_in_step(kind, field.id, picks);
    let mode = is_cartesian(recipe);
    let shown = fields_for(kind).iter().filter(is_shown);
    shown.filter(move |field| is_in_mode(mode, field.id))
}

fn is_in_step(kind: SketchToolKind, field: &str, picks: usize) -> bool {
    let Some(before) = picks_before_width(kind) else {
        return true;
    };
    let is_center_arc = before == 3 && picks == 2;
    match field {
        "secondary" => picks >= before,
        CENTER_ARC_SIZE => is_center_arc,
        _ => picks < before && !is_center_arc,
    }
}

/// The sizes that the picks give, with the field of each size. The last pick can be the pointer.
pub(super) fn picked_sizes(kind: SketchToolKind, points: &[ToolPoint]) -> Vec<(&'static str, f64)> {
    use SketchToolKind as K;
    let [start, end, ..] = sized_picks(kind, points) else {
        return Vec::new();
    };
    let base = [start.at, end.at];
    match (kind, aimed_share(kind)) {
        (K::Rectangle, _) => side_sizes(base, 1.0),
        (K::CenterRectangle, _) => side_sizes(base, 2.0),
        (K::Circle | K::Polygon | K::Ellipse, _) => vec![aimed_sizes(base, 1.0)[0]],
        (K::Line, _) => aimed_sizes(base, 1.0).into(),
        (_, Some(share)) => match &points[2..] {
            [] => aimed_sizes(base, share).into(),
            later => vec![later_size(kind, base, later)],
        },
        _ => Vec::new(),
    }
}

/// The size that the third pick or the fourth pick gives.
fn later_size(
    kind: SketchToolKind,
    base: [[f64; 2]; 2],
    later: &[ToolPoint],
) -> (&'static str, f64) {
    use SketchToolKind as K;
    let third = later[0].at;
    match kind {
        K::ArcSlot | K::SlotCenterPointArc => match later.get(1) {
            Some(side) => ("secondary", arc_slot_width(kind, (base, third), side.at)),
            None => (CENTER_ARC_SIZE, center_arc_size(kind, base, third)),
        },
        K::ThreePointArc => ("secondary", radius_through(base, third)),
        K::CenterPointArc => ("secondary", sweep_angle(base, third)),
        _ => ("secondary", width_at(kind, base, third)),
    }
}

/// The radius or the sweep of the center arc of a slot.
fn center_arc_size(kind: SketchToolKind, base: [[f64; 2]; 2], third: [f64; 2]) -> f64 {
    match kind {
        SketchToolKind::SlotCenterPointArc => sweep_angle(base, third),
        _ => radius_through(base, third),
    }
}

/// The full width of an arc slot that has its side at `side`.
fn arc_slot_width(
    kind: SketchToolKind,
    (base, third): ([[f64; 2]; 2], [f64; 2]),
    side: [f64; 2],
) -> f64 {
    let (center, on_arc) = match kind {
        SketchToolKind::SlotCenterPointArc => (base[0], base[1]),
        _ => (center_through(base, third), base[0]),
    };
    2.0 * (distance(center, side) - distance(center, on_arc)).abs()
}

/// Each segment of a line chain has its own sizes, thus only its last two picks count.
fn sized_picks(kind: SketchToolKind, points: &[ToolPoint]) -> &[ToolPoint] {
    match kind {
        SketchToolKind::Line => &points[points.len().saturating_sub(2)..],
        _ => points,
    }
}

/// The width and the height between two corners, or `share` times as much from a center.
fn side_sizes([start, end]: [[f64; 2]; 2], share: f64) -> Vec<(&'static str, f64)> {
    let [width, height] = [end[0] - start[0], end[1] - start[1]].map(|side| side.abs() * share);
    vec![("primary", width), ("secondary", height)]
}

/// The shorter angular sweep (radians) from `start` to `end` around `center`.
fn sweep_angle([center, start]: [[f64; 2]; 2], end: [f64; 2]) -> f64 {
    let a_start = (start[1] - center[1]).atan2(start[0] - center[0]);
    let a_end = (end[1] - center[1]).atan2(end[0] - center[0]);
    let ccw = (a_end - a_start).rem_euclid(std::f64::consts::TAU);
    if ccw <= std::f64::consts::PI {
        ccw
    } else {
        std::f64::consts::TAU - ccw
    }
}

/// The length and the direction between two picks, which show only `share` of the length.
fn aimed_sizes([start, end]: [[f64; 2]; 2], share: f64) -> [(&'static str, f64); 2] {
    let offset = [end[0] - start[0], end[1] - start[1]];
    let reach = offset[0].hypot(offset[1]);
    [
        ("primary", reach / share),
        ("angle", offset[1].atan2(offset[0])),
    ]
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
    if let Some(check) = check_offset(before, after, (sketch, sheet)) {
        return check;
    }
    if let Some(check) = check_typed_radius(after, sketch, sheet) {
        return check;
    }
    if is_unusable(before, after, sketch, sheet) {
        return SketchPickCheck::Refused {
            field: None,
            reason: None,
        };
    }
    check_sizes(before, after, sketch, sheet)
}

/// True when the tool cannot use the newest pick at all.
fn is_unusable(
    before: &SketchToolRecipe,
    after: &SketchToolRecipe,
    sketch: &Sketch2D,
    sheet: &ParameterSheet,
) -> bool {
    repeats_curve(before, after)
        || needs_line(after, sketch)
        || has_no_circle(after, sketch, sheet)
        || invalid_tangent_arc_pick(after, sketch, sheet)
}

/// True when a `TangentArc` pick is not a valid curve endpoint (step 0) or cannot form a valid
/// tangent continuation arc (step 1).
fn invalid_tangent_arc_pick(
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

/// True when the newest pick of Tangent Circle is not a line, because the tool supports no other
/// curve.
fn needs_line(recipe: &SketchToolRecipe, sketch: &Sketch2D) -> bool {
    let newest = recipe
        .entities
        .last()
        .and_then(|pick| pick.split('@').next()?.parse().ok());
    let is_line = |id| sketch.line(SketchEntityId(id)).is_ok();
    recipe.kind == SketchToolKind::TangentCircle && !newest.is_none_or(is_line)
}

/// True when no circle goes through the picks of a tool with three points on its curve, or when
/// a center-point arc has a zero radius.
fn has_no_circle(recipe: &SketchToolRecipe, sketch: &Sketch2D, sheet: &ParameterSheet) -> bool {
    if !draws_arc_through_picks(recipe.kind) {
        return false;
    }
    let Ok(points) = recipe.resolve_points(sketch, sheet) else {
        return false;
    };
    match (recipe.kind, points.as_slice()) {
        (_, [first, second]) => distance(first.at, second.at) <= DIRECTION_TOL,
        // The typed radius of a slot gives an arc for each place.
        (SketchToolKind::ArcSlot, [a, b, c]) => side_of([a.at, b.at], c.at).abs() <= DIRECTION_TOL,
        // A slot has no width at this pick; its sizes tell whether it has a center arc.
        (SketchToolKind::SlotCenterPointArc, _) => false,
        (_, [_, _, _]) => placement(recipe, points, sheet).is_err(),
        _ => false,
    }
}

fn draws_arc_through_picks(kind: SketchToolKind) -> bool {
    use SketchToolKind as K;
    matches!(
        kind,
        K::ThreePointArc
            | K::ThreePointCircle
            | K::CenterPointArc
            | K::ArcSlot
            | K::SlotCenterPointArc
    )
}

fn check_sizes(
    before: &SketchToolRecipe,
    after: &SketchToolRecipe,
    sketch: &Sketch2D,
    sheet: &ParameterSheet,
) -> SketchPickCheck {
    let has_sizes = !before.points.is_empty()
        && !uses_contract(before.kind)
        && draws_shape(before)
        && sizes_have_steps(before.kind);
    if !has_sizes {
        return SketchPickCheck::Fits;
    }
    match check_typed_sizes(before, sheet) {
        SketchPickCheck::Fits => check_shape(before, after, sketch, sheet),
        typed => typed,
    }
}

/// The shape of `after` must have a size when the pick is done.
fn check_shape(
    before: &SketchToolRecipe,
    after: &SketchToolRecipe,
    sketch: &Sketch2D,
    sheet: &ParameterSheet,
) -> SketchPickCheck {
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
    let is_rect = matches!(
        recipe.kind,
        SketchToolKind::Rectangle | SketchToolKind::CenterRectangle
    );
    let mut draws_nothing = false;
    for field in step_fields(recipe) {
        match check_one_typed_size(recipe, (field.id, field.dimension), is_rect, sheet) {
            SketchPickCheck::DrawsNothing => draws_nothing = true,
            SketchPickCheck::Fits => {}
            stop => return stop,
        }
    }
    if draws_nothing {
        SketchPickCheck::DrawsNothing
    } else {
        SketchPickCheck::Fits
    }
}

fn check_one_typed_size(
    recipe: &SketchToolRecipe,
    (field_id, dim): (&'static str, Dimension),
    is_rect: bool,
    sheet: &ParameterSheet,
) -> SketchPickCheck {
    let is_len = dim == Dimension::Length;
    let must_pos = is_len || is_sweep(recipe.kind, field_id);
    let refused = |reason| SketchPickCheck::Refused {
        field: Some(field_id),
        reason,
    };
    match recipe.optional(field_id, sheet) {
        Err(cause) if is_len || dim == Dimension::Angle => refused(Some(cause.to_string())),
        Ok(Some(0.0)) if is_len && is_rect => SketchPickCheck::DrawsNothing,
        Ok(Some(0.0)) if DISTANCES.contains(&field_id) => SketchPickCheck::Fits,
        Ok(Some(size)) if must_pos && size <= 0.0 => refused(None),
        _ => SketchPickCheck::Fits,
    }
}

fn is_sweep(kind: SketchToolKind, field: &str) -> bool {
    matches!(
        (kind, field),
        (SketchToolKind::CenterPointArc, "secondary")
            | (SketchToolKind::SlotCenterPointArc, CENTER_ARC_SIZE)
    )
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
    let offset = pointed_distance(recipe, sketch, sheet)?;
    let offset = offset.map(|size| (offset_stage::DISTANCE, size));
    let sizes = sizes_in_mode(recipe, picked_sizes(recipe.kind, &points));
    let sizes = sizes.into_iter().chain(offset);
    let show = |(id, size): (&'static str, f64)| {
        let mut fields = fields_for(recipe.kind).iter();
        let field = fields.find(|field| field.id == id)?;
        let size = Quantity::new(size, field.dimension);
        let shown = sheet.units().format_display(size);
        Some(shown.map(|text| (id, text)))
    };
    let shown: Result<Vec<_>, _> = sizes.filter_map(show).collect();
    shown.map_err(|cause| recipe.refused(&format!("a size with units: {cause}")))
}

/// What the tool still needs, or `None` when it can finish.
pub(super) fn missing_picks(recipe: &SketchToolRecipe) -> Option<String> {
    let picks = picks_for(recipe.kind);
    let (entities, points) = (recipe.entities.len(), recipe.points.len());
    // Centerline changes the selected lines, or draws a new one.
    if recipe.kind == SketchToolKind::Centerline && entities > 0 {
        return None;
    }
    if entities < picks.entities {
        let expected = picks.entities;
        return Some(format!("{expected} selected entities, got {entities}"));
    }
    // A typed distance of Offset needs no position: the result is inside the source.
    if recipe.kind == SketchToolKind::Offset && !recipe.text(offset_stage::DISTANCE).is_empty() {
        return None;
    }
    let expected = points_needed(recipe, picks.points);
    (points < expected).then(|| format!("{expected} points, got {points}"))
}

/// Typed sizes replace all points after the first.
fn points_needed(recipe: &SketchToolRecipe, all: usize) -> usize {
    let sizes = typed_shape(recipe.kind);
    let typed = !sizes.is_empty() && sizes.iter().all(|id| !recipe.text(id).is_empty());
    if typed {
        return 1;
    }
    all - usize::from(has_typed_width(recipe))
}
