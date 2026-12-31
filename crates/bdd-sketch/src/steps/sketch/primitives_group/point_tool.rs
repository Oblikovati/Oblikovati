// SPDX-License-Identifier: GPL-2.0-only
//! The Point command and the Center Point format in the live window (#4430).

use super::common;
use crate::{
    a11y::A11yNode,
    steps::{
        expect,
        sketch::{
            curve_format,
            pick::{self, Target},
            shared_asserts::{active_sketch_entities, entity_points_cm},
            trace,
        },
    },
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

type Place = [f64; 2];

pub(super) const CENTER_POINT: &str = "Center Point";
/// Two places away from the axes of the sketch and from the points of the fixtures, in centimeters.
pub(super) const PLACES: [Place; 2] = [[0.63, 0.57], [-0.66, 0.44]];
const OPEN_TIME: Duration = Duration::from_millis(600);
const CHANGE_TIME: Duration = Duration::from_secs(3);
/// The view of an empty sketch, in centimeters.
const VIEW: f64 = 3.0;

/// The control of the ribbon. The browser has an item with the same name.
fn format_button(world: &BddWorld) -> Option<A11yNode> {
    let nodes = world.query_widgets().ok()?;
    let mut named = nodes.into_iter().filter(|node| node.name == CENTER_POINT);
    named.rfind(|node| !node.role.contains("tree") && node.center().is_some())
}

/// Bring the control on the screen. A narrow window folds its panel.
fn shown_format_button(world: &mut BddWorld) -> A11yNode {
    common::click_ui(world, "Sketch");
    for opener in ["Format", "More Format commands"] {
        if let Some(button) = wait_for(OPEN_TIME, || format_button(world)) {
            return button;
        }
        common::click_ui(world, opener);
    }
    let button = wait_for(OPEN_TIME, || format_button(world));
    button.expect("ribbon: expected the control Center Point")
}

fn makes_center_points(world: &BddWorld) -> bool {
    let client = world.client().expect("wire client");
    let view = client
        .sketch()
        .format_modes()
        .expect("sketch.getFormatModes");
    view.modes.center_point
}

/// Give the Center Point format of the ribbon the state `on` with a click.
///
/// # Example
/// `point_tool::set_format(world, true)`
pub(in crate::steps::sketch) fn set_format(world: &mut BddWorld, on: bool) {
    if makes_center_points(world) != on {
        // The format stays on in the application, thus the next scenario must not get this window.
        world.shell.isolated_profile = true;
        let at = shown_format_button(world).center();
        let at = at.expect("bounds of the control");
        world.click_at(at).expect("click the control");
    }
    let settled = wait_for(CHANGE_TIME, || {
        (makes_center_points(world) == on).then_some(())
    });
    assert!(settled.is_some(), "Center Point format: expected {on}");
}

/// Start Point, with a view of the area near the origin.
///
/// # Example
/// `point_tool::start(world)`
pub(super) fn start(world: &mut BddWorld) {
    pick::look_at_area(world, [0.0; 2], VIEW);
    common::invoke_tool(world, "Sketch.Point");
}

/// Click each of `places`, and see one more point after all clicks.
///
/// # Example
/// `point_tool::place(world, &point_tool::PLACES)`
pub(super) fn place(world: &mut BddWorld, places: &[Place]) {
    for at in places {
        pick::click(world, Target::At(*at));
    }
    trace::has_more(world, "point", places.len());
}

/// The points of the sketch from the oldest to the newest one, without the sketch origin.
fn points(world: &BddWorld) -> Vec<Place> {
    let rows = active_sketch_entities(world);
    let points = rows.iter().filter(|row| row.kind == "point").skip(1);
    points.flat_map(entity_points_cm).collect()
}

/// The point `number` is drawn as a cross, or as a dot; the first one after the origin is 0.
///
/// # Example
/// `point_tool::is_cross(world, 0, true)`
pub(super) fn is_cross(world: &mut BddWorld, number: usize, cross: bool) {
    let points = points(world);
    let at = points.get(number);
    let at = *at.unwrap_or_else(|| panic!("point {number}: expected it in {points:?} (cm)"));
    pick::point_is_cross(world, at, cross);
}

/// Open the menu of the point `number`.
///
/// # Example
/// `point_tool::open_menu(world, 0)`
pub(super) fn open_menu(world: &mut BddWorld, number: usize) {
    pick::look_at_sketch(world);
    let at = points(world)[number];
    pick::right_click(world, Target::At(at));
    expect::menu_open(world, true);
}

/// Choose Center Point in the menu of the point `number`.
///
/// # Example
/// `point_tool::convert(world, 0)`
pub(super) fn convert(world: &mut BddWorld, number: usize) {
    open_menu(world, number);
    curve_format::choose_row(world, CENTER_POINT);
}
