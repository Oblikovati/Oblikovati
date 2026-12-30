// SPDX-License-Identifier: GPL-2.0-only
//! The Chamfer panel of a sketch in the live window (#4430): the steps type the sizes and click the
//! edges or the corners.

use super::{
    common,
    fillet_b::{rect_edge, rect_edge_mid},
};
use crate::{
    steps::{
        expect,
        sketch::{
            dimensions_group::round_tool,
            measure_tool,
            pick::{self, Target},
            primitives_group::rect_tool,
            trace,
        },
    },
    world::BddWorld,
};

pub(super) const DISTANCE: &str = "Distance";
pub(super) const SECOND: &str = "Second distance";
pub(super) const ANGLE: &str = "Angle";
/// A line is along an axis when it leaves this axis by less than this, in centimeters.
const ALONG_CM: f64 = 1.0e-6; // tol:test
const ON_EDGE: f64 = 0.35;
const BESIDE_TEXT: f64 = 0.2;

/// Start Chamfer.
///
/// # Example
/// `chamfer_tool::open(world)`
pub(super) fn open(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
    expect::panel_open(world, &["Chamfer"], true);
}

/// Type a value in each field of `sizes`.
///
/// # Example
/// `chamfer_tool::enter(world, &[(chamfer_tool::DISTANCE, "2")])`
pub(super) fn enter(world: &mut BddWorld, sizes: &[(&str, &str)]) {
    for (field, value) in sizes {
        common::click_ui(world, field);
        rect_tool::replace_all(world, value);
        expect::field_value(world, field, value);
    }
}

/// Click two sides of the rectangle, such as "top" and then "left".
///
/// # Example
/// `chamfer_tool::click_edges(world, "top", "left")`
pub(super) fn click_edges(world: &mut BddWorld, first: &str, second: &str) {
    pick::look_at_sketch(world);
    let places = [first, second].map(|side| rect_edge_mid(world, side));
    for at in places {
        pick::click(world, Target::At(at));
    }
}

/// A place on a side of the rectangle, away from its middle point.
///
/// # Example
/// `pick::click(world, chamfer_tool::on_edge(world, "top"))`
pub(super) fn on_edge(world: &BddWorld, side: &str) -> Target {
    let [from, to] = rect_edge(world, side);
    Target::At([0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * ON_EDGE))
}

/// Click the two ends of a side of the rectangle, from left to right.
///
/// # Example
/// `chamfer_tool::click_corners(world, "top")`
pub(super) fn click_corners(world: &mut BddWorld, side: &str) {
    pick::look_at_sketch(world);
    let level = rect_edge_mid(world, side)[1];
    let corners = ["left", "right"].map(|end| [rect_edge_mid(world, end)[0], level]);
    for at in corners {
        pick::click(world, Target::At(at));
    }
}

/// Make a chamfer between two sides with the sizes `sizes`, and leave the command.
///
/// # Example
/// `chamfer_tool::create(world, &[(chamfer_tool::DISTANCE, "2")], ["top", "left"])`
pub(super) fn create(world: &mut BddWorld, sizes: &[(&str, &str)], [first, second]: [&str; 2]) {
    open(world);
    enter(world, sizes);
    click_edges(world, first, second);
    trace::has_more(world, "line", 1);
    round_tool::leave(world);
}

/// A place on the newest line that is not along an axis: the diagonal of the chamfer.
/// The text of its dimension can cover the middle.
fn diagonal(world: &BddWorld) -> Target {
    let rows = common::active_sketch_entities(world);
    let lines = rows.iter().filter(|row| row.kind == "line");
    let mut ends =
        lines.filter_map(|row| <[[f64; 2]; 2]>::try_from(common::entity_points_cm(row)).ok());
    let is_oblique =
        |[from, to]: &[[f64; 2]; 2]| (0..2).all(|axis| (from[axis] - to[axis]).abs() > ALONG_CM);
    let found = ends.rfind(is_oblique);
    let [from, to] = found.expect("sketch: expected an oblique line");
    Target::At([0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * BESIDE_TEXT))
}

/// Leave the command, and measure the diagonal of the newest chamfer.
///
/// # Example
/// `chamfer_tool::measure_diagonal(world)`
pub(super) fn measure_diagonal(world: &mut BddWorld) {
    round_tool::leave(world);
    pick::look_at_sketch(world);
    let at = diagonal(world);
    measure_tool::select(world, &[at]);
}
