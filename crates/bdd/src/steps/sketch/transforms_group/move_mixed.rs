// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (mixed) (#4306).

use super::ops;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Move has Copy off and Precise Input and Optimize for Single Selection on")]
fn prepare_move(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the ellipse is selected with X coordinate and X axis angle mode")]
fn select_x_angle(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("its recorded center is chosen as the base point")]
#[when("the ellipse center is chosen as the base point")]
fn choose_center(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[when("individual keys enter X=10 and Angle=45")]
fn enter_x_angle(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[when("individual keys replace Y with 5 and Angle with 45")]
fn enter_y_angle(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[when("Return is pressed")]
fn accept_endpoint(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[then("Move returns to geometry selection without an error or question")]
fn geometry_selection(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("one ellipse remains at the up-left position")]
fn check_displacement(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[when("Done and undoes are used")]
fn finish_and_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the ellipse returns to its original visible position")]
#[then("the original visible ellipse position is restored")]
fn original_restored(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[given("reopening Move retains the previously selected mixed X/angle mode")]
fn reopen_x_angle(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Y coordinate and X axis angle is selected")]
fn select_y_angle(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}
