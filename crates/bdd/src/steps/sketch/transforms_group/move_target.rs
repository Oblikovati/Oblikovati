// SPDX-License-Identifier: GPL-2.0-only
//! The rectangle of the Move fixture and its measured targets (#4430).

use super::super::{
    dimensions_group::line_tool,
    measure_tool,
    pick::{self, Target},
};
use super::{
    move_setup::{self, PLAIN},
    rotate_state::{self, Place},
    rotate_tool::{self, DIMENSIONS, RELATIONS},
    shift_tool::{self, MOVE},
};
use crate::{steps::expect, world::BddWorld};

/// The lower end of the edge before the displacements, in centimeters.
pub(super) const START: Place = [-17.4642, -23.4575];
/// The two measured targets.
pub(super) const FIRST: Place = [-17.4642, -20.2352];
pub(super) const SECOND: Place = [-17.4642, -18.6644];
/// The end of the edge that has the circle.
const CIRCLE_END: f64 = -14.4642;
/// The edge that does not move.
const FIXED_EDGE: f64 = -26.4575;
/// The first displacement has this many pixels on the screen in the scenario.
const FIRST_PIXELS: f64 = 40.0;
/// The fixture has four decimals.
const SAME_CM: f64 = 1.0e-3; // tol:test
/// One pixel of the view, when 40 pixels are the first displacement. The step that measures the
/// result compares all three decimals.
const PLACED_CM: f64 = 0.081; // tol:test
/// The question about the dimensions has this title.
const QUESTION: &str = "Relax Dimensions";

fn is_at(found: Place, wanted: Place, near: f64) -> bool {
    (found[0] - wanted[0]).hypot(found[1] - wanted[1]) < near
}

/// The number of the line with both ends on the second coordinate `level`.
fn edge_at(world: &BddWorld, level: f64, near: f64) -> usize {
    let count = rotate_state::curves(world)
        .iter()
        .filter(|curve| curve.points.len() == 2)
        .count();
    let is_edge = |line: &usize| {
        let ends = line_tool::ends(world, *line);
        ends.iter().all(|end| (end[1] - level).abs() < near)
    };
    let found = (0..count).find(is_edge);
    found.unwrap_or_else(|| panic!("rectangle: expected an edge at {level} cm"))
}

/// The rectangle of the fixture has its 30 mm width, and the circle is at the end of the edge.
///
/// # Example
/// `move_target::is_fixture(world)`
pub(super) fn is_fixture(world: &BddWorld) {
    edge_at(world, START[1], SAME_CM);
    edge_at(world, FIXED_EDGE, SAME_CM);
    circle_is_at(world, START[1], SAME_CM);
    expect::text_shown(world, &["30"]);
}

fn circle_is_at(world: &BddWorld, level: f64, near: f64) {
    let center = shift_tool::center_of(world, "circle");
    let wanted = [CIRCLE_END, level];
    assert!(
        is_at(center, wanted, near),
        "circle: expected {wanted:?}, got {center:?} (cm)"
    );
}

/// The sketch has a point at `place`.
///
/// # Example
/// `move_target::has_point(world, move_target::FIRST)`
pub(super) fn has_point(world: &BddWorld, place: Place) {
    let rows = super::ops::active_sketch_entities(world);
    let points = rows.iter().filter(|row| row.kind == "point");
    let mut places = points.flat_map(super::ops::entity_points_cm);
    assert!(
        places.any(|at| is_at(at, place, SAME_CM)),
        "sketch: expected a point at {place:?} (cm)"
    );
}

/// Look at the rectangle with the first target 40 pixels away from the edge.
///
/// # Example
/// `move_target::frame(world)`
pub(super) fn frame(world: &BddWorld) {
    let middle = [START[0], (FIXED_EDGE + SECOND[1]) * 0.5];
    let mut size = FIRST[1] - FIXED_EDGE;
    for _ in 0..2 {
        pick::look_at_area(world, middle, size);
        size *= pixels_of_first(world) / FIRST_PIXELS;
    }
}

fn pixels_of_first(world: &BddWorld) -> f64 {
    let [from, to] = pick::pixels_at(world, &[START, FIRST])[..] else {
        panic!("target: expected two pixels");
    };
    f64::from(to[0] - from[0]).hypot(f64::from(to[1] - from[1]))
}

/// Start Move with one selection, and with these two policies.
///
/// # Example
/// `move_target::open(world, "Always")`
pub(super) fn open(world: &mut BddWorld, dimensions: &str) {
    move_setup::open(world, PLAIN);
    rotate_tool::set_policy(world, DIMENSIONS, dimensions);
    rotate_tool::set_policy(world, RELATIONS, "Never");
}

/// Click the edge at the second coordinate of `end`, away from its middle.
///
/// # Example
/// `move_target::pick_edge(world, move_target::START)`
pub(super) fn pick_edge(world: &mut BddWorld, end: Place) {
    rotate_tool::pick_lines(world, &[edge_at(world, end[1], PLACED_CM)]);
}

/// Click the edge and its lower end as the base point.
///
/// # Example
/// `move_target::pick_edge_and_base(world, move_target::START)`
pub(super) fn pick_edge_and_base(world: &mut BddWorld, end: Place) {
    pick_edge(world, end);
    shift_tool::pick_base(world, MOVE, end);
}

/// Click the fixed point at `target` as the end point.
///
/// # Example
/// `move_target::pick_target(world, move_target::FIRST)`
pub(super) fn pick_target(world: &mut BddWorld, target: Place) {
    let base = rotate_state::picks(world).center;
    shift_tool::pick_end(world, [target[0] - base[0], target[1] - base[1]]);
}

/// The question about the dimensions is open. Answer it with Yes, and give the base point when the
/// command asks for it.
///
/// # Example
/// `move_target::relax(world, move_target::FIRST)`
pub(super) fn relax(world: &mut BddWorld, base: Place) {
    asks_to_relax(world);
    super::ops::click_ui(world, "Yes");
    expect::text_absent(world, &["Yes"]);
    let nodes = world.query_widgets().expect("query widgets");
    if nodes
        .iter()
        .any(|node| node.name.contains("Select base point"))
    {
        pick::click(world, Target::At(base));
    }
    rotate_tool::note_center(world, base);
}

/// The question about the dimensions is open.
///
/// # Example
/// `move_target::asks_to_relax(world)`
pub(super) fn asks_to_relax(world: &BddWorld) {
    expect::panel_open(world, &[QUESTION], true);
    expect::widget_enabled(world, &["Yes", "No"], true);
}

/// The edge moved to `target` together with the circle, and the opposite edge did not move.
///
/// # Example
/// `move_target::is_widened(world, move_target::FIRST)`
pub(super) fn is_widened(world: &mut BddWorld, target: Place) {
    shift_tool::is_moved_with_others(world);
    stays_at(world, target);
}

/// The edge is at `target` with the circle, and the opposite edge is at its first place.
///
/// # Example
/// `move_target::stays_at(world, move_target::SECOND)`
pub(super) fn stays_at(world: &BddWorld, target: Place) {
    let ends = line_tool::ends(world, edge_at(world, target[1], PLACED_CM));
    assert!(
        ends.iter().any(|end| is_at(*end, target, PLACED_CM)),
        "edge: expected an end at {target:?}, got {ends:?} (cm)"
    );
    edge_at(world, FIXED_EDGE, SAME_CM);
    circle_is_at(world, target[1], PLACED_CM);
}

/// Measure the end of the edge at `place`.
///
/// # Example
/// `move_target::measure(world, move_target::FIRST)`
pub(super) fn measure(world: &mut BddWorld, place: Place) {
    measure_tool::select(world, &[Target::At(place)]);
}
