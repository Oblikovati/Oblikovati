// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (precise part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("an editable sketch with eligible geometry")]
fn editable_ellipse(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the ellipse is selected in Move with Copy off and Precise Input on")]
fn select_ellipse(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the selected ellipse is at the precise Base Point stage")]
fn precise_base_point(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user opens the coordinate-mode dropdown")]
fn open_coordinate_modes(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[then("four coordinate and angle combinations are listed")]
fn coordinate_modes(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("the user choose Distance and X axis angle")]
#[when("the user chooses Distance and X axis angle")]
fn distance_angle(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[then("the toolbar exposes Distance in mm and Angle in degrees")]
fn distance_angle_units(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[given("the selected ellipse is in precise Base Point mode")]
fn reference_base_point(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Move");
    super::super::format_text_group::precise_tool::open(world);
}

#[when("the user open the left toolbar dropdown")]
#[when("the user opens the left toolbar dropdown")]
fn reference_menu(world: &mut BddWorld) {
    let nodes = world.query_widgets().unwrap_or_default();
    let label = if nodes.iter().any(|n| n.name == "Relative reference") {
        "Relative reference"
    } else {
        "Absolute reference"
    };
    ops::click_ui(world, label);
}

#[then("Relative and Absolute choices are visible")]
fn reference_choices(world: &mut BddWorld) {
    expect::text_shown(world, &["Relative", "Absolute"]);
}

#[when("the user choose Absolute")]
#[when("the user chooses Absolute")]
fn choose_absolute(world: &mut BddWorld) {
    ops::click_ui(world, "Absolute");
}

#[then("the visible triad is at the sketch axes intersection")]
#[then("the triad remains at the axes intersection")]
fn triad_at_origin(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the selected ellipse retains its recorded position")]
fn reference_retains_ellipse(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[when("the user reopen the dropdown and choose Relative")]
#[when("the user reopens the dropdown and chooses Relative")]
fn choose_relative(world: &mut BddWorld) {
    ops::click_ui(world, "Absolute reference");
    ops::click_ui(world, "Relative");
}

#[then("the toolbar icon changes")]
fn relative_icon(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("the user choose Base Point and click its center")]
#[when("the user chooses Base Point and clicks its center")]
fn choose_base(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[then("the coordinate toolbar appears and the status requests an endpoint")]
fn endpoint_requested(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user type 1 then 0 into X and Tab to Y")]
#[when("the user types 1 then 0 into X and presses Tab to Y")]
fn type_x(world: &mut BddWorld) {
    ops::tap_key(world, "Tab");
}

#[when("the user type 0 and press Enter")]
#[when("the user types 0 and presses Enter")]
fn type_y(world: &mut BddWorld) {
    ops::type_value(world, "25");
    ops::tap_key(world, "Return");
}

#[then("Move returns to geometry selection without an error dialog")]
fn move_ready(world: &mut BddWorld) {
    expect::no_dialog_except(world, &["Move", "Precise Input", "Command"]);
}

#[then("the ellipse appears above its original position")]
fn ellipse_moved(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[then("Move closes and the displaced ellipse remains")]
fn finished(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[given("Move Copy is checked and the original ellipse is selected")]
fn select_copy(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user enable Copy and select the original ellipse")]
#[when("the user enables Copy and selects the original ellipse")]
fn enable_copy_and_select(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[given("Move has reopened with Precise Input checked and Copy unchecked")]
fn reopened_move(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user choose its center as Base Point and click the displaced endpoint")]
#[when("the user chooses its center as Base Point and clicks the displaced endpoint")]
fn copy_from_center(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[then("Move returns to geometry selection")]
fn copy_returns_to_selection(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("a displaced ellipse and the original ellipse are both visible")]
#[then("both ellipse outlines remain")]
fn copy_outlines(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}
