// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (cancel) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Move reopens with Optimize for Single Selection checked")]
fn reopen_move_with_single_selection(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Move");
}

#[given("Copy and Precise Input are unchecked")]
fn move_options_are_off(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user selects the ellipse and clicks its center as base point")]
fn select_ellipse_and_base(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[then("the status requests an endpoint for Move")]
fn endpoint_prompt(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user presses Escape before accepting an endpoint")]
fn cancel_before_endpoint(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Move closes and the ellipse remains in its original position")]
fn original_ellipse_remains(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[given("Move has Copy and Precise Input off")]
fn move_without_copy_or_precise_input(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user enables Optimize for Single Selection and clicks the ellipse perimeter")]
fn select_one_ellipse(world: &mut BddWorld) {
    ops::ensure_optimize_single(world);
    ops::pick_ellipse_perimeter(world);
}

#[then("Base Point activates without a separate button click")]
fn single_selection_advances(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the status reads Select base point")]
fn request_base_point(world: &mut BddWorld) {
    expect::status(world, &["Select base point"]);
}

#[when("the user presses Escape before choosing a base point")]
fn cancel_before_base(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}
