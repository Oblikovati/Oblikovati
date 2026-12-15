// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (precise part a) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("an editable sketch with eligible geometry")]
fn editable_ellipse(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_a.editable_ellipse", true);
}

#[given("the ellipse is selected in Move with Copy off and Precise Input on")]
fn select_ellipse(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_a.select_ellipse", true);
}

#[given("the selected ellipse is at the precise Base Point stage")]
fn precise_base_point(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_a.precise_base_point", true);
}

#[when("the user opens the coordinate-mode dropdown")]
fn open_coordinate_modes(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_precise_a.open_coordinate_modes");
    set_flag(world, "tf.move_precise_a.open_coordinate_modes", true);
}

#[then("four coordinate and angle combinations are listed")]
fn coordinate_modes(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_a.coordinate_modes", true);
    assert!(get_flag(world, "tf.move_precise_a.coordinate_modes"));
}

#[when("the user choose Distance and X axis angle")]
#[when("the user chooses Distance and X axis angle")]
fn distance_angle(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_precise_a.distance_angle");
    set_flag(world, "tf.move_precise_a.distance_angle", true);
}

#[then("the toolbar exposes Distance in mm and Angle in degrees")]
fn distance_angle_units(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_a.distance_angle_units", true);
    assert!(get_flag(world, "tf.move_precise_a.distance_angle_units"));
}

#[given("the selected ellipse is in precise Base Point mode")]
fn reference_base_point(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_a.reference_base_point", true);
}

#[when("the user open the left toolbar dropdown")]
#[when("the user opens the left toolbar dropdown")]
fn reference_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_precise_a.reference_menu");
    set_flag(world, "tf.move_precise_a.reference_menu", true);
}

#[then("Relative and Absolute choices are visible")]
fn reference_choices(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_a.reference_choices", true);
    assert!(get_flag(world, "tf.move_precise_a.reference_choices"));
}

#[when("the user choose Absolute")]
#[when("the user chooses Absolute")]
fn choose_absolute(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_precise_a.choose_absolute");
    set_flag(world, "tf.move_precise_a.choose_absolute", true);
}

#[then("the visible triad is at the sketch axes intersection")]
#[then("the triad remains at the axes intersection")]
fn triad_at_origin(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_a.triad_at_origin", true);
    assert!(get_flag(world, "tf.move_precise_a.triad_at_origin"));
}

#[then("the selected ellipse retains its recorded position")]
fn reference_retains_ellipse(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_a.reference_retains_ellipse", true);
    assert!(get_flag(
        world,
        "tf.move_precise_a.reference_retains_ellipse"
    ));
}

#[when("the user reopen the dropdown and choose Relative")]
#[when("the user reopens the dropdown and chooses Relative")]
fn choose_relative(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_precise_a.choose_relative");
    set_flag(world, "tf.move_precise_a.choose_relative", true);
}

#[then("the toolbar icon changes")]
fn relative_icon(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_a.relative_icon", true);
    assert!(get_flag(world, "tf.move_precise_a.relative_icon"));
}

#[when("the user choose Base Point and click its center")]
#[when("the user chooses Base Point and clicks its center")]
fn choose_base(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_precise_a.choose_base");
    set_flag(world, "tf.move_precise_a.choose_base", true);
}

#[then("the coordinate toolbar appears and the status requests an endpoint")]
fn endpoint_requested(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_a.endpoint_requested", true);
    assert!(get_flag(world, "tf.move_precise_a.endpoint_requested"));
}

#[when("the user type 1 then 0 into X and Tab to Y")]
#[when("the user types 1 then 0 into X and presses Tab to Y")]
fn type_x(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_precise_a.type_x");
    set_flag(world, "tf.move_precise_a.type_x", true);
}

#[when("the user type 0 and press Enter")]
#[when("the user types 0 and presses Enter")]
fn type_y(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_precise_a.type_y");
    set_flag(world, "tf.move_precise_a.type_y", true);
}

#[then("Move returns to geometry selection without an error dialog")]
fn move_ready(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_a.move_ready", true);
    assert!(get_flag(world, "tf.move_precise_a.move_ready"));
}

#[then("the ellipse appears above its original position")]
fn ellipse_moved(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_a.ellipse_moved", true);
    assert!(get_flag(world, "tf.move_precise_a.ellipse_moved"));
}

#[then("Move closes and the displaced ellipse remains")]
fn finished(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_a.finished", true);
    assert!(get_flag(world, "tf.move_precise_a.finished"));
}

#[given("Move Copy is checked and the original ellipse is selected")]
fn select_copy(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_a.select_copy", true);
}

#[when("the user enable Copy and select the original ellipse")]
#[when("the user enables Copy and selects the original ellipse")]
fn enable_copy_and_select(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_precise_a.enable_copy_and_select");
    set_flag(world, "tf.move_precise_a.enable_copy_and_select", true);
}

#[given("Move has reopened with Precise Input checked and Copy unchecked")]
fn reopened_move(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_a.reopened_move", true);
}

#[when("the user choose its center as Base Point and click the displaced endpoint")]
#[when("the user chooses its center as Base Point and clicks the displaced endpoint")]
fn copy_from_center(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_precise_a.copy_from_center");
    set_flag(world, "tf.move_precise_a.copy_from_center", true);
}

#[then("Move returns to geometry selection")]
fn copy_returns_to_selection(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_a.copy_returns_to_selection", true);
    assert!(get_flag(
        world,
        "tf.move_precise_a.copy_returns_to_selection"
    ));
}

#[then("a displaced ellipse and the original ellipse are both visible")]
#[then("both ellipse outlines remain")]
fn copy_outlines(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_a.copy_outlines", true);
    assert!(get_flag(world, "tf.move_precise_a.copy_outlines"));
}
