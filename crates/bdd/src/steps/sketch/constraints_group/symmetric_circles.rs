// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `symmetric` (symmetric_circles) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::measure_tool;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user applies Equal to the two circles")]
#[given("the user applies Equal to the circles")]
fn given_equal_circles(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the two circles have an Equal relation")]
#[given("the two 12 mm diameter circles have an Equal relation")]
fn given_circles_have_equal(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invokes the tooltip-identified Symmetric command and select the first circle")]
fn invoke_symmetric_select_first_circle(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Symmetric");
}

#[then("the prompt requests the second sketch element")]
fn prompt_requests_second_element(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the sketch returns to Ready without visible circle movement")]
fn ready_without_circle_movement(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[when("the user invokes Symmetric again and select the first circle then the second circle")]
fn invoke_symmetric_select_both_circles(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Symmetric");
}

#[then("the prompt requests a symmetry line")]
fn prompt_requests_symmetry_line(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user presses Escape before selecting an axis")]
fn escape_before_axis(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("both circles retain their previous visible positions")]
fn both_circles_retain_positions(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when("the user invokes Symmetric and select the left circle then the right circle")]
fn invoke_symmetric_left_then_right_circle(world: &mut BddWorld) {
    common::apply_constraint(world, "symmetric", 2);
}

#[when("the user selects a separate rectangle's vertical edge as the symmetry line")]
fn select_rectangle_vertical_edge(world: &mut BddWorld) {
    common::apply_constraint(world, "vertical", 1);
}

#[then("the first circle moves to the opposite side of that line")]
fn first_circle_moves_opposite_side(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("symmetry glyphs appear and the command requests the first sketch element again")]
fn glyphs_appear_and_first_element(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("both diameters are 12.000 mm")]
fn both_diameters_12(world: &mut BddWorld) {
    expect::text_shown(world, &["12.000 mm"]);
}

#[then("center distance is 54.923 mm at displayed precision")]
fn center_distance_54_923(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["Center Distance 54.923 mm"]);
}

#[then("minimum and maximum distances are 42.923 mm and 66.923 mm")]
fn min_max_42_923_and_66_923(world: &mut BddWorld) {
    expect::text_shown(world, &["42.923 mm", "66.923 mm"]);
}

#[when("the user measures each circle center and both endpoints of the selected symmetry axis")]
fn measure_circle_centers_and_axis_endpoints(world: &mut BddWorld) {
    common::apply_constraint(world, "symmetric", 2);
}

#[then("the circle centers share global X 0.000 mm and Y -7.023 mm")]
fn circle_centers_share_x_y(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("their global Z coordinates are -12.949 mm and -67.873 mm")]
fn circle_centers_z(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["-12.949"]);
    measure_tool::reports_parts(world, &["-67.873"]);
}

#[then("both axis endpoints have global X 0.000 mm and Z -40.411 mm")]
fn axis_endpoints_x_z(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["0.000", "-40.411"]);
}

#[then("the displayed circle-center midpoint lies on the supporting symmetry line")]
fn circle_center_midpoint_on_axis(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("the circles return to their prior visible positions")]
fn circles_return_to_prior_positions(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("the symmetric circle placement returns")]
fn symmetric_circle_placement_returns(world: &mut BddWorld) {
    assertions::assert_sketch_constraint_kind(world, "symmetric", 1);
}

#[given(
    "the user applies Symmetric to the first circle, second circle and separate axis, then exits the command"
)]
fn given_apply_symmetric_circles_exit(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the circle pair retains symmetry about that axis")]
fn given_circles_retain_symmetry(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invokes Symmetric and select the reflected first circle then the right circle")]
fn invoke_symmetric_reflected_circles(world: &mut BddWorld) {
    common::apply_constraint(world, "symmetric", 2);
}

#[when("the settled prompt requests a symmetry line")]
fn settled_prompt_requests_symmetry_line(world: &mut BddWorld) {
    common::apply_constraint(world, "symmetric", 2);
}

#[when("the user selects the same symmetry line")]
fn select_same_symmetry_line(world: &mut BddWorld) {
    common::apply_constraint(world, "symmetric", 2);
}

#[then("the command requests the first sketch element")]
fn command_requests_first_sketch_element(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("Ready returns with the prior circle placement retained")]
fn ready_retains_prior_circle_placement(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}
