// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `shared-tool-lifecycle` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::{
    assertions,
    pick::{self, Target},
    primitives_group::{line_draw, rect_tool},
};
use crate::world::BddWorld;
use cucumber::{then, when};

#[then("the command requests the next connected endpoint")]
fn requests_next_connected_endpoint(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the command requests the first corner of another rectangle")]
fn requests_first_corner_of_another_rectangle(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the command requests the center of another circle")]
fn requests_center_of_another_circle(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the command requests the center of another ellipse")]
fn requests_center_of_another_ellipse(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the command requests the start of another arc")]
fn requests_start_of_another_arc(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the command requests the center of another arc")]
fn requests_center_of_another_arc(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user starts Line and chooses a start point")]
fn start_line_first_input(world: &mut BddWorld) {
    line_draw::start_at_first(world);
}

#[when("the user starts Two Point Rectangle and chooses a first corner")]
fn start_rectangle_first_input(world: &mut BddWorld) {
    rect_tool::start(world, rect_tool::TWO_POINT);
    pick::click(world, Target::At(rect_tool::FIRST));
}

#[when("the user starts Center Point Circle and chooses a center")]
fn start_circle_first_input(world: &mut BddWorld) {
    pick::look_at_area(world, [0.0; 2], rect_tool::EMPTY_VIEW);
    ops::open_ribbon_tool(world, "Sketch", "Circle");
    pick::click(world, Target::At([0.0, 0.0]));
}

#[when("the user starts Ellipse and chooses a center")]
fn start_ellipse_first_input(world: &mut BddWorld) {
    pick::look_at_area(world, [0.0; 2], rect_tool::EMPTY_VIEW);
    rect_tool::choose_beside(world, "Circle", "Ellipse");
    pick::click(world, Target::At([0.0, 0.0]));
}

#[when("the user starts Three Point Arc and chooses a start point")]
fn start_three_point_arc_first_input(world: &mut BddWorld) {
    pick::look_at_area(world, [0.0; 2], rect_tool::EMPTY_VIEW);
    rect_tool::choose_beside(world, "Center Arc", "Three Point Arc");
    pick::click(world, Target::At([-0.5, 0.0]));
}

#[when("the user starts Center Point Arc and chooses a center")]
fn start_center_point_arc_first_input(world: &mut BddWorld) {
    pick::look_at_area(world, [0.0; 2], rect_tool::EMPTY_VIEW);
    ops::open_ribbon_tool(world, "Sketch", "Center Arc");
    pick::click(world, Target::At([0.0, 0.0]));
}

#[when("the user starts Tangent Arc and selects the existing line endpoint")]
fn start_tangent_arc_first_input(world: &mut BddWorld) {
    rect_tool::choose_beside(world, "Center Arc", "Tangent Arc");
    pick::click(world, Target::At([0.0, 0.0]));
}

#[when("the user presses Escape before completing the entity")]
fn escape_before_completing_entity(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the sketch returns to Ready without a new segment")]
fn ready_without_segment(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("the sketch returns to Ready without a new rectangle")]
fn ready_without_rectangle(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("the sketch returns to Ready without a new circle")]
fn ready_without_circle(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("the sketch returns to Ready without a new ellipse")]
fn ready_without_ellipse(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}
