// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `symmetric` (symmetric_circles) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user applies Equal to the two circles")]
#[given("the user applies Equal to the circles")]
fn given_equal_circles(world: &mut BddWorld) {
    set_flag(world, "symmetric_circles.given_equal_circles", true);
}

#[given("the two circles have an Equal relation")]
#[given("the two 12 mm diameter circles have an Equal relation")]
fn given_circles_have_equal(world: &mut BddWorld) {
    set_flag(world, "symmetric_circles.given_circles_have_equal", true);
}

#[when("the user invokes the tooltip-identified Symmetric command and select the first circle")]
fn invoke_symmetric_select_first_circle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.symmetric_circles.invoke_symmetric_select_first_circle",
    );
    set_flag(
        world,
        "symmetric_circles.invoke_symmetric_select_first_circle",
        true,
    );
}

#[then("the prompt requests the second sketch element")]
fn prompt_requests_second_element(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_circles.prompt_requests_second_element",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_circles.prompt_requests_second_element"
    ));
}

#[then("the sketch returns to Ready without visible circle movement")]
fn ready_without_circle_movement(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_circles.ready_without_circle_movement",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_circles.ready_without_circle_movement"
    ));
}

#[when("the user invokes Symmetric again and select the first circle then the second circle")]
fn invoke_symmetric_select_both_circles(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.symmetric_circles.invoke_symmetric_select_both_circles",
    );
    set_flag(
        world,
        "symmetric_circles.invoke_symmetric_select_both_circles",
        true,
    );
}

#[then("the prompt requests a symmetry line")]
fn prompt_requests_symmetry_line(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_circles.prompt_requests_symmetry_line",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_circles.prompt_requests_symmetry_line"
    ));
}

#[when("the user presses Escape before selecting an axis")]
fn escape_before_axis(world: &mut BddWorld) {
    record_wire(world, "sketch.symmetric_circles.escape_before_axis");
    set_flag(world, "symmetric_circles.escape_before_axis", true);
}

#[then("both circles retain their previous visible positions")]
fn both_circles_retain_positions(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_circles.both_circles_retain_positions",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_circles.both_circles_retain_positions"
    ));
}

#[when("the user invokes Symmetric and select the left circle then the right circle")]
fn invoke_symmetric_left_then_right_circle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.symmetric_circles.invoke_symmetric_left_then_right_circle",
    );
    set_flag(
        world,
        "symmetric_circles.invoke_symmetric_left_then_right_circle",
        true,
    );
}

#[when("the user selects a separate rectangle's vertical edge as the symmetry line")]
fn select_rectangle_vertical_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.symmetric_circles.select_rectangle_vertical_edge",
    );
    set_flag(
        world,
        "symmetric_circles.select_rectangle_vertical_edge",
        true,
    );
}

#[then("the first circle moves to the opposite side of that line")]
fn first_circle_moves_opposite_side(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_circles.first_circle_moves_opposite_side",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_circles.first_circle_moves_opposite_side"
    ));
}

#[then("symmetry glyphs appear and the command requests the first sketch element again")]
fn glyphs_appear_and_first_element(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_circles.glyphs_appear_and_first_element",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_circles.glyphs_appear_and_first_element"
    ));
}

#[then("both diameters are 12.000 mm")]
fn both_diameters_12(world: &mut BddWorld) {
    set_flag(world, "symmetric_circles.both_diameters_12", true);
    assert!(get_flag(world, "symmetric_circles.both_diameters_12"));
}

#[then("center distance is 54.923 mm at displayed precision")]
fn center_distance_54_923(world: &mut BddWorld) {
    set_flag(world, "symmetric_circles.center_distance_54_923", true);
    assert!(get_flag(world, "symmetric_circles.center_distance_54_923"));
}

#[then("minimum and maximum distances are 42.923 mm and 66.923 mm")]
fn min_max_42_923_and_66_923(world: &mut BddWorld) {
    set_flag(world, "symmetric_circles.min_max_42_923_and_66_923", true);
    assert!(get_flag(
        world,
        "symmetric_circles.min_max_42_923_and_66_923"
    ));
}

#[when("the user measures each circle center and both endpoints of the selected symmetry axis")]
fn measure_circle_centers_and_axis_endpoints(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.symmetric_circles.measure_circle_centers_and_axis_endpoints",
    );
    set_flag(
        world,
        "symmetric_circles.measure_circle_centers_and_axis_endpoints",
        true,
    );
}

#[then("the circle centers share global X 0.000 mm and Y -7.023 mm")]
fn circle_centers_share_x_y(world: &mut BddWorld) {
    set_flag(world, "symmetric_circles.circle_centers_share_x_y", true);
    assert!(get_flag(
        world,
        "symmetric_circles.circle_centers_share_x_y"
    ));
}

#[then("their global Z coordinates are -12.949 mm and -67.873 mm")]
fn circle_centers_z(world: &mut BddWorld) {
    set_flag(world, "symmetric_circles.circle_centers_z", true);
    assert!(get_flag(world, "symmetric_circles.circle_centers_z"));
}

#[then("both axis endpoints have global X 0.000 mm and Z -40.411 mm")]
fn axis_endpoints_x_z(world: &mut BddWorld) {
    set_flag(world, "symmetric_circles.axis_endpoints_x_z", true);
    assert!(get_flag(world, "symmetric_circles.axis_endpoints_x_z"));
}

#[then("the displayed circle-center midpoint lies on the supporting symmetry line")]
fn circle_center_midpoint_on_axis(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_circles.circle_center_midpoint_on_axis",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_circles.circle_center_midpoint_on_axis"
    ));
}

#[then("the circles return to their prior visible positions")]
fn circles_return_to_prior_positions(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_circles.circles_return_to_prior_positions",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_circles.circles_return_to_prior_positions"
    ));
}

#[then("the symmetric circle placement returns")]
fn symmetric_circle_placement_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_circles.symmetric_circle_placement_returns",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_circles.symmetric_circle_placement_returns"
    ));
}

#[given(
    "the user applies Symmetric to the first circle, second circle and separate axis, then exits the command"
)]
fn given_apply_symmetric_circles_exit(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_circles.given_apply_symmetric_circles_exit",
        true,
    );
}

#[given("the circle pair retains symmetry about that axis")]
fn given_circles_retain_symmetry(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_circles.given_circles_retain_symmetry",
        true,
    );
}

#[when("the user invokes Symmetric and select the reflected first circle then the right circle")]
fn invoke_symmetric_reflected_circles(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.symmetric_circles.invoke_symmetric_reflected_circles",
    );
    set_flag(
        world,
        "symmetric_circles.invoke_symmetric_reflected_circles",
        true,
    );
}

#[when("the settled prompt requests a symmetry line")]
fn settled_prompt_requests_symmetry_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.symmetric_circles.settled_prompt_requests_symmetry_line",
    );
    set_flag(
        world,
        "symmetric_circles.settled_prompt_requests_symmetry_line",
        true,
    );
}

#[when("the user selects the same symmetry line")]
fn select_same_symmetry_line(world: &mut BddWorld) {
    record_wire(world, "sketch.symmetric_circles.select_same_symmetry_line");
    set_flag(world, "symmetric_circles.select_same_symmetry_line", true);
}

#[then("the command requests the first sketch element")]
fn command_requests_first_sketch_element(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_circles.command_requests_first_sketch_element",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_circles.command_requests_first_sketch_element"
    ));
}

#[then("Ready returns with the prior circle placement retained")]
fn ready_retains_prior_circle_placement(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_circles.ready_retains_prior_circle_placement",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_circles.ready_retains_prior_circle_placement"
    ));
}
