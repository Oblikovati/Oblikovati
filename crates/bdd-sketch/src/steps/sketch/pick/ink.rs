// SPDX-License-Identifier: GPL-2.0-only
//! The color of a place of the sketch in the picture of the window (#4430).

use super::super::{
    format_text_group::curve_format::drawn_share,
    shared_asserts::{active_sketch_entities, entity_points_cm},
};
use super::{Target, locate, pixel_at, rounded, screen_sketch, shapes::ScreenSketch};
use crate::{wait::wait_for, world::BddWorld};
use oblikovati_bdd_core::steps::sketch::menu_covers;
pub(crate) use oblikovati_bdd_core::steps::sketch::pick::ink::{
    INK_TIME, has_selection_color, pixel_has_selection_color, pixel_is_green, pixel_is_selected,
    selection_color,
};

/// The arms of a cross are longer than this, and a dot is smaller, in pixels.
const ARM: i16 = 6;
/// The first point of each sketch is its origin.
const ORIGIN: u64 = 1;

/// The view shows the curve or the point `target` in the color of the selection, or in another one.
/// The pointer goes to an empty place first, because it changes the color below it.
///
/// # Example
/// `pick::target_has_selection_color(world, Target::Edge(Side::Top), true)`
pub(in crate::steps::sketch) fn target_has_selection_color(
    world: &mut BddWorld,
    target: Target,
    chosen: bool,
) {
    let at = visible_place(world, target);
    super::hover(world, Target::Empty);
    pixel_has_selection_color(world, at, chosen);
}

/// A place of `target` that no menu and no cue covers. The picture shows only the menu at a covered
/// place, thus a check there tells nothing about the sketch (#4430).
fn visible_place(world: &BddWorld, target: Target) -> [i16; 2] {
    let usual = locate(world, target);
    let (shapes, _) = screen_sketch(world);
    let others = other_places(&shapes, target).into_iter().map(rounded);
    let mut places = std::iter::once(usual).chain(others);
    let seen = places.find(|at| !menu_covers(world, *at));
    seen.unwrap_or_else(|| panic!("{target:?}: expected a part that no menu covers"))
}

/// More places on a side, on the separate line, or on the circle.
fn other_places(shapes: &ScreenSketch, target: Target) -> Vec<[f64; 2]> {
    let line = match target {
        Target::Edge(side) => shapes.edge_line(side),
        Target::Line => shapes.loose_line(),
        Target::CirclePerimeter => return around_circle(shapes),
        _ => return Vec::new(),
    };
    let parts = [0.15, 0.35, 0.6, 0.7, 0.85, 0.93];
    let on_line = |[from, to]: [[f64; 2]; 2]| {
        parts.map(|part| [0, 1].map(|axis| from[axis] + part * (to[axis] - from[axis])))
    };
    line.map(on_line).into_iter().flatten().collect()
}

fn around_circle(shapes: &ScreenSketch) -> Vec<[f64; 2]> {
    let Some([center, edge]) = shapes.circles.first() else {
        return Vec::new();
    };
    let radius = (edge[0] - center[0]).hypot(edge[1] - center[1]);
    let turns = (0..12).map(|step| f64::from(step) * std::f64::consts::TAU / 12.0 + 0.2);
    let place = |turn: f64| {
        [
            center[0] + radius * turn.cos(),
            center[1] + radius * turn.sin(),
        ]
    };
    turns.map(place).collect()
}

/// The view shows the curve `target` in green. The pointer stays, because it makes this color.
///
/// # Example
/// `pick::target_is_green(world, Target::Edge(Side::Top))`
pub(in crate::steps::sketch) fn target_is_green(world: &mut BddWorld, target: Target) {
    let at = locate(world, target);
    pixel_is_green(world, at);
}

/// The view shows the last point of the sketch as a cross, or as a dot.
///
/// # Example
/// `pick::newest_point_is_cross(world, true)`
pub(in crate::steps::sketch) fn newest_point_is_cross(world: &mut BddWorld, cross: bool) {
    let rows = active_sketch_entities(world);
    let point = rows
        .iter()
        .rev()
        .find(|row| row.kind == "point" && row.id != ORIGIN);
    let at = point.and_then(|row| entity_points_cm(row).first().copied());
    point_is_cross(world, at.expect("a point in the sketch"), cross);
}

/// The view shows the point at `at`, in centimeters, as a cross, or as a dot.
///
/// # Example
/// `pick::point_is_cross(world, [1.0, 2.0], true)`
pub(in crate::steps::sketch) fn point_is_cross(world: &mut BddWorld, at: [f64; 2], cross: bool) {
    let [x, y] = pixel_at(world, at);
    super::hover(world, Target::Empty);
    let arms = [[x - ARM, y], [x + ARM, y], [x, y - ARM], [x, y + ARM]];
    let mut drawn = 0.0;
    let settled = wait_for(INK_TIME, || {
        drawn = drawn_share(world, &arms);
        // A curve can go through one arm of a dot.
        ((drawn > 0.9) == cross && (cross || drawn < 0.6)).then_some(())
    });
    assert!(
        settled.is_some(),
        "point at {at:?}: expected a cross = {cross}, but {drawn:.2} of the arms are drawn"
    );
}
