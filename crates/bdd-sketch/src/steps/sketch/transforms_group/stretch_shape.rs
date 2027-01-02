// SPDX-License-Identifier: GPL-2.0-only
//! The rectangle, the lines, and the marked targets of the Stretch fixtures as the user sees them
//! (#4430).

use super::super::{
    assertions::sketch_dimensions,
    dimensions_group::{annotation, line_tool},
    pick,
    shared_asserts::{active_sketch_entities, distance, entity_points_cm},
};
use super::{
    rotate_picks,
    rotate_state::{self, Place},
};
use crate::world::BddWorld;

/// The fixtures have four decimals.
const MARKED_CM: f64 = 1.0e-3; // tol:test
const TARGET_PIXELS: f64 = 30.0;
const VISIBLE_CM: f64 = 0.01; // tol:test
/// Half of the side of a selection box around one end, in pixels.
const BOX_PIXELS: i16 = 30;
/// Two ends nearer than this, in centimeters, are joined.
pub(super) const JOINED_CM: f64 = 1.0e-6; // tol:test

/// The two ends of the line `number`, the left one first, or the lower one of an upright line.
pub(super) fn seen_ends(world: &BddWorld, number: usize) -> [Place; 2] {
    let ends = line_tool::ends(world, number);
    let views = ends.map(|end| pick::to_view(world, end));
    let is_level = (views[0][0] - views[1][0]).abs() > (views[0][1] - views[1][1]).abs();
    let along = usize::from(!is_level);
    match views[0][along] <= views[1][along] {
        true => ends,
        false => [ends[1], ends[0]],
    }
}

/// The lines that have a different line at each of their ends: the edges of the rectangle.
pub(super) fn edges(world: &BddWorld) -> Vec<usize> {
    let count = rotate_state::curves(world)
        .iter()
        .filter(|curve| curve.points.len() == 2)
        .count();
    let all: Vec<_> = (0..count)
        .map(|line| line_tool::ends(world, line))
        .collect();
    let is_joined = |line: usize, end: Place| {
        let mut others = all.iter().enumerate().filter(|(other, _)| *other != line);
        others.any(|(_, ends)| ends.iter().any(|at| distance(*at, end) < JOINED_CM))
    };
    let is_edge = |line: &usize| all[*line].iter().all(|end| is_joined(*line, *end));
    (0..count).filter(is_edge).collect()
}

/// The edge of the rectangle that is the farthest along the axis `along` of the view: 0 is to the
/// right, and 1 is up.
pub(super) fn far_edge(world: &BddWorld, along: usize) -> usize {
    let height = |line: &usize| {
        let ends = line_tool::ends(world, *line);
        let views = ends.map(|end| pick::to_view(world, end)[along]);
        views[0] + views[1]
    };
    let edges = edges(world).into_iter();
    let far = edges.max_by(|a, b| height(a).total_cmp(&height(b)));
    far.expect("sketch: expected a rectangle")
}

/// The place of the only point that is not the origin and not the end of a line.
///
/// # Example
/// `stretch_shape::marked_target(world)`
pub(super) fn marked_target(world: &BddWorld) -> Place {
    let curves = rotate_state::curves(world);
    let ends: Vec<Place> = curves
        .iter()
        .flat_map(|curve| curve.points.clone())
        .collect();
    let rows = active_sketch_entities(world).into_iter();
    let points = rows.filter(|row| row.kind == "point");
    let mut places = points.flat_map(|row| entity_points_cm(&row));
    let is_free = |at: &Place| {
        let others = ends.iter().chain([&[0.0; 2]]);
        others.fold(f64::INFINITY, |gap, end| gap.min(distance(*end, *at))) > JOINED_CM
    };
    places
        .find(is_free)
        .expect("sketch: expected a point that marks the target")
}

/// The right end of the lower level edge of the rectangle.
///
/// # Example
/// `stretch_shape::lower_right_corner(world)`
pub(super) fn lower_right_corner(world: &BddWorld) -> Place {
    let height = |line: &usize| pick::to_view(world, line_tool::ends(world, *line)[0])[1];
    let is_level = |line: &usize| {
        let views = line_tool::ends(world, *line).map(|end| pick::to_view(world, end));
        (views[0][0] - views[1][0]).abs() > (views[0][1] - views[1][1]).abs()
    };
    let level = edges(world).into_iter().filter(is_level);
    let lower = level.min_by(|a, b| height(a).total_cmp(&height(b)));
    seen_ends(world, lower.expect("sketch: expected a level edge"))[1]
}

/// The lower level edge of the rectangle has this length, in centimeters.
///
/// # Example
/// `stretch_shape::lower_edge_has_length(world, 11.6334)`
pub(super) fn lower_edge_has_length(world: &BddWorld, length: f64) {
    let corner = lower_right_corner(world);
    let left = lower_left_corner(world, corner);
    let found = distance(left, corner);
    assert!(
        (found - length).abs() < MARKED_CM,
        "lower edge: expected {length} cm, got {found}"
    );
}

/// The target is on the line of the lower edge, this far from its left end.
///
/// # Example
/// `stretch_shape::target_is_right_of_edge(world, 16.7610)`
pub(super) fn target_is_right_of_edge(world: &BddWorld, length: f64) {
    let left = lower_left_corner(world, lower_right_corner(world));
    let found = distance(left, marked_target(world));
    assert!(
        (found - length).abs() < MARKED_CM,
        "target: expected it {length} cm from {left:?}, got {found}"
    );
}

/// The other end of the level edge that ends at `right`.
fn lower_left_corner(world: &BddWorld, right: Place) -> Place {
    let ends = edges(world).into_iter().map(|line| seen_ends(world, line));
    let mut lefts = ends.filter(|ends| distance(ends[1], right) < JOINED_CM);
    let level = lefts.find(|ends| {
        let [left, right] = ends.map(|end| pick::to_view(world, end));
        (left[0] - right[0]).abs() > (left[1] - right[1]).abs()
    });
    level.expect("sketch: expected a level edge")[0]
}

/// The rectangle is wider than it is at the start of the scenario.
///
/// # Example
/// `stretch_shape::rectangle_is_wider(world)`
pub(super) fn rectangle_is_wider(world: &BddWorld) {
    let width = |ends: [Place; 2]| distance(ends[0], ends[1]);
    let lower = edges(world)[0];
    let before = super::super::trace::start_lines(world)[lower];
    let [before, now] = [before, line_tool::ends(world, lower)].map(width);
    assert!(
        now > before + VISIBLE_CM,
        "edge: {now} cm after {before} cm"
    );
}

/// The right end of the first line in the view.
///
/// # Example
/// `stretch_shape::right_end(world)`
pub(super) fn right_end(world: &BddWorld) -> Place {
    seen_ends(world, 0)[1]
}

/// The two opposite corners of a box around the places `upper` and `lower`, in pixels.
pub(super) fn box_around(world: &BddWorld, [upper, lower]: [Place; 2]) -> [[i16; 2]; 2] {
    let [[right, top], [left, bottom]] = [upper, lower].map(|at| pick::pixel_at(world, at));
    [
        [right + BOX_PIXELS, top - BOX_PIXELS],
        [left - BOX_PIXELS, bottom + BOX_PIXELS],
    ]
}

/// The text of the dimension `name` in the view. A value from an equation starts with `fx:`.
///
/// # Example
/// `stretch_shape::text_of(world, "d150")`
pub(super) fn text_of(world: &BddWorld, name: &str) -> String {
    let index = world.sketch.active_sketch_index;
    let rows = sketch_dimensions(world, index.expect("an open sketch"));
    let row = rows.iter().find(|row| row.name == name);
    let row = row.unwrap_or_else(|| panic!("sketch: expected the dimension {name:?}"));
    let number = ((row.value * 10.0 * 1000.0).round() / 1000.0).to_string();
    let equation = format!("fx:{number}");
    match annotation::is_shown(world, &equation) {
        true => equation,
        false => number,
    }
}

/// Look at the upper line and the marked target with 30 pixels between them.
///
/// # Example
/// `stretch_shape::frame_target(world, 3.1034)`
pub(super) fn frame_target(world: &BddWorld, distance_cm: f64) {
    let base = rotate_picks::upper_left_end(world);
    let middle = [base[0] + 1.0, base[1]];
    pick::look_at_scale(world, middle, TARGET_PIXELS / (distance_cm * 10.0));
}

/// The marked target is `distance_cm` above the upper line, and at its left end.
///
/// # Example
/// `stretch_shape::target_is_above(world, rotate_picks::upper_left_end(world), 3.1034)`
pub(super) fn target_is_above(world: &BddWorld, from: Place, distance_cm: f64) {
    let target = marked_target(world);
    let by = [target[0] - from[0], target[1] - from[1]];
    assert!(
        by[0].abs() < MARKED_CM && (by[1] - distance_cm).abs() < MARKED_CM,
        "target: expected it {distance_cm} cm above {from:?}, got {target:?}"
    );
}
