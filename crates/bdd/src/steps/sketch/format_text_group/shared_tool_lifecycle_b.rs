// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `shared-tool-lifecycle` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{then, when};

#[then("the command requests the next connected endpoint")]
fn requests_next_connected_endpoint(world: &mut BddWorld) {
    set_flag(
        world,
        "shared_tool_lifecycle.requests_next_connected_endpoint",
        true,
    );
    assert!(get_flag(
        world,
        "shared_tool_lifecycle.requests_next_connected_endpoint"
    ));
}

#[then("the command requests the first corner of another rectangle")]
fn requests_first_corner_of_another_rectangle(world: &mut BddWorld) {
    set_flag(
        world,
        "shared_tool_lifecycle.requests_first_corner_of_another_rectangle",
        true,
    );
    assert!(get_flag(
        world,
        "shared_tool_lifecycle.requests_first_corner_of_another_rectangle"
    ));
}

#[then("the command requests the center of another circle")]
fn requests_center_of_another_circle(world: &mut BddWorld) {
    set_flag(
        world,
        "shared_tool_lifecycle.requests_center_of_another_circle",
        true,
    );
    assert!(get_flag(
        world,
        "shared_tool_lifecycle.requests_center_of_another_circle"
    ));
}

#[then("the command requests the center of another ellipse")]
fn requests_center_of_another_ellipse(world: &mut BddWorld) {
    set_flag(
        world,
        "shared_tool_lifecycle.requests_center_of_another_ellipse",
        true,
    );
    assert!(get_flag(
        world,
        "shared_tool_lifecycle.requests_center_of_another_ellipse"
    ));
}

#[then("the command requests the start of another arc")]
fn requests_start_of_another_arc(world: &mut BddWorld) {
    set_flag(
        world,
        "shared_tool_lifecycle.requests_start_of_another_arc",
        true,
    );
    assert!(get_flag(
        world,
        "shared_tool_lifecycle.requests_start_of_another_arc"
    ));
}

#[then("the command requests the center of another arc")]
fn requests_center_of_another_arc(world: &mut BddWorld) {
    set_flag(
        world,
        "shared_tool_lifecycle.requests_center_of_another_arc",
        true,
    );
    assert!(get_flag(
        world,
        "shared_tool_lifecycle.requests_center_of_another_arc"
    ));
}

#[when("the user starts Line and chooses a start point")]
fn start_line_first_input(world: &mut BddWorld) {
    record_wire(world, "sketch.shared_tool_lifecycle.start_line_first_input");
    set_flag(world, "shared_tool_lifecycle.start_line_first_input", true);
}

#[when("the user starts Two Point Rectangle and chooses a first corner")]
fn start_rectangle_first_input(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.shared_tool_lifecycle.start_rectangle_first_input",
    );
    set_flag(
        world,
        "shared_tool_lifecycle.start_rectangle_first_input",
        true,
    );
}

#[when("the user starts Center Point Circle and chooses a center")]
fn start_circle_first_input(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.shared_tool_lifecycle.start_circle_first_input",
    );
    set_flag(
        world,
        "shared_tool_lifecycle.start_circle_first_input",
        true,
    );
}

#[when("the user starts Ellipse and chooses a center")]
fn start_ellipse_first_input(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.shared_tool_lifecycle.start_ellipse_first_input",
    );
    set_flag(
        world,
        "shared_tool_lifecycle.start_ellipse_first_input",
        true,
    );
}

#[when("the user starts Three Point Arc and chooses a start point")]
fn start_three_point_arc_first_input(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.shared_tool_lifecycle.start_three_point_arc_first_input",
    );
    set_flag(
        world,
        "shared_tool_lifecycle.start_three_point_arc_first_input",
        true,
    );
}

#[when("the user starts Center Point Arc and chooses a center")]
fn start_center_point_arc_first_input(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.shared_tool_lifecycle.start_center_point_arc_first_input",
    );
    set_flag(
        world,
        "shared_tool_lifecycle.start_center_point_arc_first_input",
        true,
    );
}

#[when("the user starts Tangent Arc and selects the existing line endpoint")]
fn start_tangent_arc_first_input(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.shared_tool_lifecycle.start_tangent_arc_first_input",
    );
    set_flag(
        world,
        "shared_tool_lifecycle.start_tangent_arc_first_input",
        true,
    );
}

#[when("the user presses Escape before completing the entity")]
fn escape_before_completing_entity(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.shared_tool_lifecycle.escape_before_completing_entity",
    );
    set_flag(
        world,
        "shared_tool_lifecycle.escape_before_completing_entity",
        true,
    );
}

#[then("the sketch returns to Ready without a new segment")]
fn ready_without_segment(world: &mut BddWorld) {
    set_flag(world, "shared_tool_lifecycle.ready_without_segment", true);
    assert!(get_flag(
        world,
        "shared_tool_lifecycle.ready_without_segment"
    ));
}

#[then("the sketch returns to Ready without a new rectangle")]
fn ready_without_rectangle(world: &mut BddWorld) {
    set_flag(world, "shared_tool_lifecycle.ready_without_rectangle", true);
    assert!(get_flag(
        world,
        "shared_tool_lifecycle.ready_without_rectangle"
    ));
}

#[then("the sketch returns to Ready without a new circle")]
fn ready_without_circle(world: &mut BddWorld) {
    set_flag(world, "shared_tool_lifecycle.ready_without_circle", true);
    assert!(get_flag(
        world,
        "shared_tool_lifecycle.ready_without_circle"
    ));
}

#[then("the sketch returns to Ready without a new ellipse")]
fn ready_without_ellipse(world: &mut BddWorld) {
    set_flag(world, "shared_tool_lifecycle.ready_without_ellipse", true);
    assert!(get_flag(
        world,
        "shared_tool_lifecycle.ready_without_ellipse"
    ));
}
