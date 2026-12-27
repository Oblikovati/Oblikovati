// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (cancel) (#4306).

use super::ops;
use crate::steps::expect;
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
fn endpoint_prompt(_world: &mut BddWorld) {
    expect::not_implemented("the status requests an endpoint for Move");
}

#[when("the user presses Escape before accepting an endpoint")]
fn cancel_before_endpoint(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Move closes and the ellipse remains in its original position")]
fn original_ellipse_remains(_world: &mut BddWorld) {
    expect::not_implemented("Move closes and the ellipse remains in its original position");
}

#[given("Move has Copy and Precise Input off")]
fn move_without_copy_or_precise_input(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user enables Optimize for Single Selection and clicks the ellipse perimeter")]
fn select_one_ellipse(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[then("Base Point activates without a separate button click")]
fn single_selection_advances(_world: &mut BddWorld) {
    expect::not_implemented("Base Point activates without a separate button click");
}

#[then("the status reads Select base point")]
fn request_base_point(world: &mut BddWorld) {
    expect::status(world, &["Select base point"]);
}

#[when("the user presses Escape before choosing a base point")]
fn cancel_before_base(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}
