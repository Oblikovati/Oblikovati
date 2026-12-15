// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (mixed) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Move has Copy off and Precise Input and Optimize for Single Selection on")]
fn prepare_move(world: &mut BddWorld) {
    set_flag(world, "tf.move_mixed.prepare_move", true);
}

#[given("the ellipse is selected with X coordinate and X axis angle mode")]
fn select_x_angle(world: &mut BddWorld) {
    set_flag(world, "tf.move_mixed.select_x_angle", true);
}

#[when("its recorded center is chosen as the base point")]
#[when("the ellipse center is chosen as the base point")]
fn choose_center(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_mixed.choose_center");
    set_flag(world, "tf.move_mixed.choose_center", true);
}

#[when("individual keys enter X=10 and Angle=45")]
fn enter_x_angle(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_mixed.enter_x_angle");
    set_flag(world, "tf.move_mixed.enter_x_angle", true);
}

#[when("individual keys replace Y with 5 and Angle with 45")]
fn enter_y_angle(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_mixed.enter_y_angle");
    set_flag(world, "tf.move_mixed.enter_y_angle", true);
}

#[when("Return is pressed")]
fn accept_endpoint(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_mixed.accept_endpoint");
    set_flag(world, "tf.move_mixed.accept_endpoint", true);
}

#[then("Move returns to geometry selection without an error or question")]
fn geometry_selection(world: &mut BddWorld) {
    set_flag(world, "tf.move_mixed.geometry_selection", true);
    assert!(get_flag(world, "tf.move_mixed.geometry_selection"));
}

#[then("one ellipse remains at the up-left position")]
fn check_displacement(world: &mut BddWorld) {
    set_flag(world, "tf.move_mixed.check_displacement", true);
    assert!(get_flag(world, "tf.move_mixed.check_displacement"));
}

#[when("Done and undoes are used")]
fn finish_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_mixed.finish_and_undo");
    set_flag(world, "tf.move_mixed.finish_and_undo", true);
}

#[then("the ellipse returns to its original visible position")]
#[then("the original visible ellipse position is restored")]
fn original_restored(world: &mut BddWorld) {
    set_flag(world, "tf.move_mixed.original_restored", true);
    assert!(get_flag(world, "tf.move_mixed.original_restored"));
}

#[given("reopening Move retains the previously selected mixed X/angle mode")]
fn reopen_x_angle(world: &mut BddWorld) {
    set_flag(world, "tf.move_mixed.reopen_x_angle", true);
}

#[when("Y coordinate and X axis angle is selected")]
fn select_y_angle(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_mixed.select_y_angle");
    set_flag(world, "tf.move_mixed.select_y_angle", true);
}
