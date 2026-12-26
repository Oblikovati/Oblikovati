// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `shared-tool-lifecycle` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[then("the command requests the next connected endpoint")]
fn requests_next_connected_endpoint(_world: &mut BddWorld) {
    expect::not_implemented("the command requests the next connected endpoint");
}

#[then("the command requests the first corner of another rectangle")]
fn requests_first_corner_of_another_rectangle(_world: &mut BddWorld) {
    expect::not_implemented("the command requests the first corner of another rectangle");
}

#[then("the command requests the center of another circle")]
fn requests_center_of_another_circle(_world: &mut BddWorld) {
    expect::not_implemented("the command requests the center of another circle");
}

#[then("the command requests the center of another ellipse")]
fn requests_center_of_another_ellipse(_world: &mut BddWorld) {
    expect::not_implemented("the command requests the center of another ellipse");
}

#[then("the command requests the start of another arc")]
fn requests_start_of_another_arc(_world: &mut BddWorld) {
    expect::not_implemented("the command requests the start of another arc");
}

#[then("the command requests the center of another arc")]
fn requests_center_of_another_arc(_world: &mut BddWorld) {
    expect::not_implemented("the command requests the center of another arc");
}

#[when("the user starts Line and chooses a start point")]
fn start_line_first_input(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user starts Two Point Rectangle and chooses a first corner")]
fn start_rectangle_first_input(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user starts Center Point Circle and chooses a center")]
fn start_circle_first_input(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user starts Ellipse and chooses a center")]
fn start_ellipse_first_input(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user starts Three Point Arc and chooses a start point")]
fn start_three_point_arc_first_input(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user starts Center Point Arc and chooses a center")]
fn start_center_point_arc_first_input(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user starts Tangent Arc and selects the existing line endpoint")]
fn start_tangent_arc_first_input(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user presses Escape before completing the entity")]
fn escape_before_completing_entity(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the sketch returns to Ready without a new segment")]
fn ready_without_segment(_world: &mut BddWorld) {
    expect::not_implemented("the sketch returns to Ready without a new segment");
}

#[then("the sketch returns to Ready without a new rectangle")]
fn ready_without_rectangle(_world: &mut BddWorld) {
    expect::not_implemented("the sketch returns to Ready without a new rectangle");
}

#[then("the sketch returns to Ready without a new circle")]
fn ready_without_circle(_world: &mut BddWorld) {
    expect::not_implemented("the sketch returns to Ready without a new circle");
}

#[then("the sketch returns to Ready without a new ellipse")]
fn ready_without_ellipse(_world: &mut BddWorld) {
    expect::not_implemented("the sketch returns to Ready without a new ellipse");
}
