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
            curve_format,
            dimensions_group::{annotation, round_tool},
            measure_tool,
            pick::{self, Target},
            primitives_group::{
                rect_shape::{ends_of, lines},
                rect_tool,
            },
            trace,
        },
    },
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

pub(super) const DISTANCE: &str = "Distance";
pub(super) const SECOND: &str = "Second distance";
pub(super) const ANGLE: &str = "Angle";
pub(super) const SINGLE_DISTANCE: &str = "Single Distance";
pub(super) const TWO_DISTANCES: &str = "Two Distances";
pub(super) const DISTANCE_ANGLE: &str = "Distance and Angle";
/// A line is along an axis when it leaves this axis by less than this, in centimeters.
const ALONG_CM: f64 = 1.0e-6; // tol:test
/// The solver can turn a free side by a small angle; a chamfer has a larger slope, in centimeters.
const SLOPE_CM: f64 = 0.01; // tol:test
const PANEL_TIME: Duration = Duration::from_millis(3000);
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

/// Select the method that has all fields of `sizes`.
///
/// # Example
/// `chamfer_tool::choose_method(world, &[(chamfer_tool::ANGLE, "30")])`
pub(super) fn choose_method(world: &mut BddWorld, sizes: &[(&str, &str)]) {
    let has = |field| sizes.iter().any(|(id, _)| *id == field);
    let method = match (has(SECOND), has(ANGLE)) {
        (true, _) => TWO_DISTANCES,
        (_, true) => DISTANCE_ANGLE,
        _ => SINGLE_DISTANCE,
    };
    common::click_ui(world, method);
    expect::widget_checked(world, &[method], true);
}

/// The panel has no field with a name of `fields`.
///
/// # Example
/// `chamfer_tool::has_no_field(world, &[chamfer_tool::ANGLE])`
pub(super) fn has_no_field(world: &BddWorld, fields: &[&str]) {
    let gone = wait_for(PANEL_TIME, || {
        let nodes = world.query_widgets().ok()?;
        let is_field = |name: &str| fields.contains(&name);
        (!nodes.iter().any(|node| is_field(&node.name))).then_some(())
    });
    assert!(gone.is_some(), "Chamfer: expected no field of {fields:?}");
}

/// Open the menu with the parameters and the recent values of the field `field`.
///
/// # Example
/// `chamfer_tool::open_value_menu(world, "Radius")`
pub(super) fn open_value_menu(world: &mut BddWorld, field: &str) {
    common::click_ui(world, &format!("{field} menu"));
    expect::menu_open(world, true);
}

/// Choose the recent value `value` in the menu of the field `field`.
///
/// # Example
/// `chamfer_tool::choose_recent(world, "Radius", "2")`
pub(super) fn choose_recent(world: &mut BddWorld, field: &str, value: &str) {
    open_value_menu(world, field);
    curve_format::choose_row(world, value);
}

/// Start General Dimension and open the editor of the dimension `name`. More than one dimension can
/// show the text `text`, thus each one is opened until the editor has this name.
///
/// # Example
/// `chamfer_tool::edit_named(world, "d57", "1")`
pub(super) fn edit_named(world: &mut BddWorld, name: &str, text: &str) {
    round_tool::leave(world);
    let nodes = world.query_widgets().expect("query widgets");
    let shown = nodes.iter().filter(|node| annotation::is_label(node, text));
    let places: Vec<_> = shown.filter_map(|node| node.center()).collect();
    for at in &places {
        round_tool::press_d(world);
        world.click_at(*at).expect("click the dimension");
        expect::text_shown(world, &["Edit Dimension"]);
        let title = format!("Edit Dimension : {name}");
        let nodes = world.query_widgets().expect("query widgets");
        if nodes.iter().any(|node| node.name.starts_with(&title)) {
            return;
        }
        round_tool::leave(world);
    }
    panic!(
        "dimension {name}: expected it at one of the {} texts {text:?}",
        places.len()
    );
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
    choose_method(world, sizes);
    enter(world, sizes);
    click_edges(world, first, second);
    trace::has_more(world, "line", 1);
    round_tool::leave(world);
}

/// A place on the newest line that is not along an axis: the diagonal of the chamfer.
/// The text of its dimension can cover the middle.
fn is_diagonal([from, to]: &[[f64; 2]; 2]) -> bool {
    (0..2).all(|axis| (from[axis] - to[axis]).abs() > SLOPE_CM)
}

/// The lengths of the diagonals from left to right, and of all other lines, in centimeters.
///
/// # Example
/// `let [diagonals, sides] = chamfer_tool::lengths(world);`
pub(super) fn lengths(world: &BddWorld) -> [Vec<f64>; 2] {
    let mut ends: Vec<_> = lines(world).iter().map(ends_of).collect();
    ends.sort_by(|a, b| (a[0][0] + a[1][0]).total_cmp(&(b[0][0] + b[1][0])));
    let (diagonals, sides): (Vec<_>, Vec<_>) = ends.into_iter().partition(is_diagonal);
    [diagonals, sides].map(|group| {
        group
            .iter()
            .map(|[a, b]| (a[0] - b[0]).hypot(a[1] - b[1]))
            .collect()
    })
}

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
