// SPDX-License-Identifier: GPL-2.0-only
//! The Tangent Circle command in the live window (#4430): the ribbon list beside Circle, clicks on
//! the supports, and the shape of the new circle.

use super::super::{
    dimensions_group::annotation,
    pick::{self, Side, Target},
    shared_asserts::{active_sketch_entities, entity_points_cm},
};
use super::{
    rect_shape::{CHANGE_TIME, Ends, ROUNDED_MM, ends_of, gap_mm, lines},
    rect_tool::{choose_beside, no_warning},
};
use crate::{steps::expect, wait::wait_for, world::BddWorld};

type Place = [f64; 2];

const PROMPTS: [&str; 3] = [
    "Select first line",
    "Select second line",
    "Select third line",
];
const GLYPH: &str = "Tangent constraint";
/// The place in the scenario state for the number of circles before the command.
const CIRCLES_BEFORE: &str = "circles_before";
/// The place in the scenario state for the sides of the rectangle on the screen.
const SIDES_BEFORE: &str = "sides_before";
/// A side that moves less than this is at the same place for the user.
const VISIBLE_PIXELS: f64 = 1.0;
/// The radii of the ellipse in `ellipse-dimensioned.opd`, in centimeters: its annotations show
/// 8 and 4. The contract gives only its center.
const ELLIPSE_RADII: Place = [0.8, 0.4];
/// The ellipse has a named point at each quarter; no pick of these places is on one.
const ELLIPSE_PLACES: i32 = 20;

fn circles(world: &BddWorld) -> Vec<(Place, f64)> {
    let rows = active_sketch_entities(world).into_iter();
    let circles = rows.filter(|row| row.kind == "circle");
    circles
        .map(|row| (entity_points_cm(&row)[0], row.radius))
        .collect()
}

/// Start Tangent Circle from the list beside Circle, and remember the circles and the shape.
pub(super) fn start(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let count = circles(world).len().to_string();
    world.sketch.kv.insert(CIRCLES_BEFORE.into(), count);
    annotation::note_shape(world);
    choose_beside(world, "Circle", "Tangent Circle");
    asks_for(world, 0);
}

/// Click the supports `sides` one after the other.
pub(super) fn select(world: &mut BddWorld, sides: &[Side]) {
    for side in sides {
        pick::click(world, Target::Edge(*side));
    }
}

/// The command waits for the line `number`, and no warning is open. The first one is 0.
pub(super) fn asks_for(world: &BddWorld, number: usize) {
    expect::status(world, &[PROMPTS[number]]);
    no_warning(world);
}

/// The sketch has `count` more circles than before the command.
pub(super) fn added(world: &BddWorld, count: usize) {
    let before = world.sketch.kv.get(CIRCLES_BEFORE);
    let before: usize = before.and_then(|count| count.parse().ok()).unwrap_or(0);
    let wanted = before + count;
    let is_there = || (circles(world).len() == wanted).then_some(());
    let settled = wait_for(CHANGE_TIME, is_there);
    let found = circles(world);
    assert!(
        settled.is_some(),
        "circles: expected {wanted}, got {found:?}"
    );
}

/// The newest circle touches three sides of the rectangle, and its center is between the sides.
pub(super) fn touches_three_sides(world: &BddWorld) {
    let found = circles(world);
    let (center, radius) = *found.last().expect("a circle in the sketch");
    let sides: Vec<Ends> = lines(world).iter().map(ends_of).collect();
    let gaps: Vec<f64> = sides
        .iter()
        .map(|side| gap_to_line(center, *side))
        .collect();
    let touched = gaps
        .iter()
        .filter(|gap| (*gap - radius * 10.0).abs() < ROUNDED_MM);
    let count = touched.count();
    assert!(
        count >= 3,
        "circle {found:?}: expected 3 tangent sides, got {count} of {sides:?}"
    );
    let is_between = |axis: usize| {
        let places = sides.iter().flatten().map(|end| end[axis]);
        let (low, high) = places.fold((f64::MAX, f64::MIN), |(low, high), at| {
            (low.min(at), high.max(at))
        });
        low < center[axis] && center[axis] < high
    };
    assert!(
        is_between(0) && is_between(1),
        "center {center:?}: expected it between {sides:?}"
    );
}

/// The distance in millimeters from `at` to the straight line through both ends.
fn gap_to_line(at: Place, [from, to]: Ends) -> f64 {
    let along = [to[0] - from[0], to[1] - from[1]];
    let across = along[0] * (at[1] - from[1]) - along[1] * (at[0] - from[0]);
    across.abs() * 100.0 / gap_mm(from, to)
}

/// The command ended without a new circle.
pub(super) fn ended_empty(world: &BddWorld) {
    expect::status(world, &["Ready"]);
    added(world, 0);
}

/// The supports are the four sides of one rectangle, each at a different place.
pub(super) fn has_four_supports(world: &BddWorld) {
    pick::look_at_sketch(world);
    let [top, left, right, bottom] = pick::sides_on_screen(world);
    let apart = [right - left, bottom - top];
    let is_open = apart.iter().all(|gap| *gap > VISIBLE_PIXELS);
    assert!(
        is_open,
        "supports: expected width and height, got {apart:?} pixels"
    );
}

/// The view shows `count` or more marks of a tangent relation.
pub(super) fn glyphs_shown(world: &BddWorld, count: usize) {
    let shown = || {
        let nodes = world.query_widgets().unwrap_or_default();
        nodes.iter().filter(|node| node.name == GLYPH).count()
    };
    let found = wait_for(CHANGE_TIME, || (shown() >= count).then_some(()));
    assert!(
        found.is_some(),
        "{GLYPH:?} marks: expected {count}, got {}",
        shown()
    );
}

/// Remember the sides of the rectangle and their directions on the screen.
pub(super) fn note_sides(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let places = pick::sides_on_screen(world);
    let noted = serde_json::to_string(&places).expect("sides as JSON");
    world.sketch.kv.insert(SIDES_BEFORE.into(), noted);
}

/// The side `side` of the rectangle is `moved` on the screen after [`note_sides`].
pub(super) fn side_moved(world: &BddWorld, side: Side, moved: bool) {
    let noted = world.sketch.kv.get(SIDES_BEFORE);
    let before: [f64; 4] =
        serde_json::from_str(noted.expect("sides before the edit")).expect("sides as JSON");
    let as_wanted = || {
        let now = pick::sides_on_screen(world)[side as usize];
        ((now - before[side as usize]).abs() > VISIBLE_PIXELS) == moved
    };
    let found = wait_for(CHANGE_TIME, || as_wanted().then_some(()));
    let now = pick::sides_on_screen(world);
    assert!(
        found.is_some(),
        "side {side:?}: expected moved = {moved}, got {before:?}, then {now:?}"
    );
}

/// Click the lowest part of the ellipse of the fixture, beside its named points.
pub(super) fn click_ellipse_bottom(world: &mut BddWorld) {
    let rows = active_sketch_entities(world);
    let ellipse = rows.iter().find(|row| row.kind == "ellipse");
    let [x, y] = entity_points_cm(ellipse.expect("an ellipse in the fixture"))[0];
    let places = (0..ELLIPSE_PLACES).map(|number| {
        let turn = (f64::from(number) + 0.5) / f64::from(ELLIPSE_PLACES) * std::f64::consts::TAU;
        [
            x + ELLIPSE_RADII[0] * turn.cos(),
            y + ELLIPSE_RADII[1] * turn.sin(),
        ]
    });
    let lowest = places.max_by_key(|place| pick::pixel_at(world, *place)[1]);
    pick::click(world, Target::At(lowest.expect("a place on the ellipse")));
}

/// Each circle that the command made is away, and the other curves did not change.
pub(super) fn only_supports_remain(world: &BddWorld) {
    added(world, 0);
    annotation::shape_unmoved(world);
}
