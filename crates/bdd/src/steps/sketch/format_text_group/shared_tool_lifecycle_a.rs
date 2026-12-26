// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `shared-tool-lifecycle` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/sketch-line/empty-xy.opd` is open with Sketch1 being edited and Ready"
)]
fn open_line_empty_xy(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/sketch-line/empty-xy.opd");
}

#[given(
    "a writable copy of `fixtures/cad/ellipse/empty-yz.opd` is open with Sketch1 being edited and Ready"
)]
fn open_ellipse_empty_yz(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/ellipse/empty-yz.opd");
}

#[given(
    "a writable copy of `fixtures/cad/arc-tangent/line-start.opd` is open with Sketch1 being edited and Ready"
)]
fn open_tangent_arc_line_start(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/arc-tangent/line-start.opd");
}

#[when("the user starts Line and clicks a start point and a distinct endpoint")]
fn start_and_place_line(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user starts Two Point Rectangle and clicks two diagonally opposite corners")]
fn start_and_place_rectangle(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when(
    "the user starts Center Point Circle and clicks a center and a distinct circumference point"
)]
fn start_and_place_circle(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user starts Ellipse and chooses a center, first-axis point and point on the ellipse")]
fn start_and_place_ellipse(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when(
    "the user starts Three Point Arc and chooses a start, end and noncollinear point on the arc"
)]
fn start_and_place_three_point_arc(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user starts Center Point Arc and chooses a center, start point and end direction")]
fn start_and_place_center_point_arc(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the accepted straight segment is visible")]
fn accepted_segment_is_visible(_world: &mut BddWorld) {
    expect::not_implemented("the accepted straight segment is visible");
}

#[then("the accepted rectangle is visible")]
fn accepted_rectangle_is_visible(_world: &mut BddWorld) {
    expect::not_implemented("the accepted rectangle is visible");
}

#[then("the accepted rectangle remains visible")]
fn accepted_rectangle_remains_visible(_world: &mut BddWorld) {
    expect::not_implemented("the accepted rectangle remains visible");
}

#[then("the accepted circle is visible")]
fn accepted_circle_is_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "circle", 1);
}

#[then("the accepted circle remains visible")]
fn accepted_circle_remains_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "circle", 1);
}

#[then("the accepted ellipse is visible")]
fn accepted_ellipse_is_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "ellipse", 1);
}

#[then("the accepted ellipse remains visible")]
fn accepted_ellipse_remains_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "ellipse", 1);
}

#[then("the accepted arc is visible")]
fn accepted_arc_is_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
}

#[then("the accepted arc remains visible")]
fn accepted_arc_remains_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
}
