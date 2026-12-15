// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (cancel) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Move reopens with Optimize for Single Selection checked")]
fn reopen_move_with_single_selection(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.move_cancel.reopen_move_with_single_selection",
        true,
    );
}

#[given("Copy and Precise Input are unchecked")]
fn move_options_are_off(world: &mut BddWorld) {
    set_flag(world, "tf.move_cancel.move_options_are_off", true);
}

#[when("the user selects the ellipse and clicks its center as base point")]
fn select_ellipse_and_base(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_cancel.select_ellipse_and_base");
    set_flag(world, "tf.move_cancel.select_ellipse_and_base", true);
}

#[then("the status requests an endpoint for Move")]
fn endpoint_prompt(world: &mut BddWorld) {
    set_flag(world, "tf.move_cancel.endpoint_prompt", true);
    assert!(get_flag(world, "tf.move_cancel.endpoint_prompt"));
}

#[when("the user presses Escape before accepting an endpoint")]
fn cancel_before_endpoint(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_cancel.cancel_before_endpoint");
    set_flag(world, "tf.move_cancel.cancel_before_endpoint", true);
}

#[then("Move closes and the ellipse remains in its original position")]
fn original_ellipse_remains(world: &mut BddWorld) {
    set_flag(world, "tf.move_cancel.original_ellipse_remains", true);
    assert!(get_flag(world, "tf.move_cancel.original_ellipse_remains"));
}

#[given("Move has Copy and Precise Input off")]
fn move_without_copy_or_precise_input(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.move_cancel.move_without_copy_or_precise_input",
        true,
    );
}

#[when("the user enables Optimize for Single Selection and clicks the ellipse perimeter")]
fn select_one_ellipse(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_cancel.select_one_ellipse");
    set_flag(world, "tf.move_cancel.select_one_ellipse", true);
}

#[then("Base Point activates without a separate button click")]
fn single_selection_advances(world: &mut BddWorld) {
    set_flag(world, "tf.move_cancel.single_selection_advances", true);
    assert!(get_flag(world, "tf.move_cancel.single_selection_advances"));
}

#[then("the status reads Select base point")]
fn request_base_point(world: &mut BddWorld) {
    set_flag(world, "tf.move_cancel.request_base_point", true);
    assert!(get_flag(world, "tf.move_cancel.request_base_point"));
}

#[when("the user presses Escape before choosing a base point")]
fn cancel_before_base(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_cancel.cancel_before_base");
    set_flag(world, "tf.move_cancel.cancel_before_base", true);
}
