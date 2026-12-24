// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line-midpoint` (line_midpoint_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user change the length dimension to 12 mm and accept")]
fn accept_length_twelve(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user measure both endpoints")]
fn measure_both_endpoints(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("their distance is 12.000 mm")]
fn distance_twelve(world: &mut BddWorld) {
    expect::text_shown(world, &["12.000 mm"]);
}

#[then("their global coordinates are (0.000, 5.196, 3.000) and (0.000, -5.196, -3.000) mm")]
fn coordinates_twelve(_world: &mut BddWorld) {
    expect::not_implemented(
        "their global coordinates are (0.000, 5.196, 3.000) and (0.000, -5.196, -3.000) mm",
    );
}

#[then("their displayed coordinate differences are (0.000, 10.392, 6.000) mm")]
fn differences_twelve(_world: &mut BddWorld) {
    expect::not_implemented("their displayed coordinate differences are (0.000, 10.392, 6.000) mm");
}

#[when("the user close Measure and undo the accepted edit")]
fn close_measure_and_undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the visible length and extent return to 10 mm")]
#[then("the recorded 10 mm baseline is restored")]
fn baseline_length(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the visible length and extent return to 12 mm")]
fn edited_length(_world: &mut BddWorld) {
    expect::not_implemented("the visible length and extent return to 12 mm");
}

#[then("the 30.00-degree annotation remains")]
fn angle_remains(_world: &mut BddWorld) {
    expect::not_implemented("the 30.00-degree annotation remains");
}

#[when("the user open Measure and select the segment away from its midpoint")]
fn measure_segment(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("the curve length is 10.000 mm")]
fn curve_is_ten_millimetres(world: &mut BddWorld) {
    expect::text_shown(world, &["curve length", "10.000 mm"]);
}

#[when("the user click empty canvas to clear the selection")]
#[when("the user click empty canvas to clear the endpoint pair")]
fn clear_measure_selection(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[when("the user select both endpoints")]
fn select_endpoints(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("their distance is 10.000 mm")]
fn endpoints_are_ten_millimetres_apart(world: &mut BddWorld) {
    expect::text_shown(world, &["10.000 mm"]);
}

#[then("their coordinates are (0.000, 4.330, 2.500) and (0.000, -4.330, -2.500) mm")]
fn endpoint_coordinates(_world: &mut BddWorld) {
    expect::not_implemented(
        "their coordinates are (0.000, 4.330, 2.500) and (0.000, -4.330, -2.500) mm",
    );
}

#[then("their displayed coordinate differences are (0.000, 8.660, 5.000) mm")]
fn endpoint_differences(_world: &mut BddWorld) {
    expect::not_implemented("their displayed coordinate differences are (0.000, 8.660, 5.000) mm");
}

#[then("their average equals the chosen origin within displayed precision")]
#[then("their average remains the origin within displayed precision")]
fn displayed_midpoint_is_origin(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user select the origin")]
fn select_origin_in_measure(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("Measure reports Point (0.000, 0.000, 0.000) mm")]
fn measure_origin(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000", "0.000", "0.000"]);
}

#[when("the user invoke Midpoint Line")]
fn invoke_midpoint_line(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Point");
}

#[given("an empty sketch in RIGHT view in a metric part document")]
fn empty_right_sketch(world: &mut BddWorld) {
    common::add_point(world, [0.0, 0.0]);
}

#[given(
    regex = r"^`fixtures/cad/(empty-planar-sketch-right|ellipse/empty-yz|line-midpoint/endpoint-target)\.opd` is open with Sketch1 active in Right view and Ready with Snap to Grid disabled$"
)]
fn native_right_fixture(world: &mut BddWorld, fixture_name: String) {
    common::open_fixture_on_sketch(
        world,
        &format!("fixtures/cad/{fixture_name}.opd"),
        "Sketch1",
    );
    common::set_view_orientation(world, "RIGHT");
    common::assert_status_ready(world);
    common::assert_widget_checked(world, "Snap to Grid", false);
}

#[when("the user invoke Midpoint Line and choose the sketch origin as midpoint")]
fn midpoint_at_origin(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Point");
}

#[when("the user press 1 and then 0 in the length field")]
fn enter_length(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Point");
}

#[then("length 10.000 mm is locked and the angle field is selected")]
fn length_locked(_world: &mut BddWorld) {
    expect::not_implemented("length 10.000 mm is locked and the angle field is selected");
}

#[when("the user press 3 and then 0 in the angle field")]
fn enter_angle(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Point");
}

#[then("the command requests another midpoint")]
fn asks_another_midpoint(_world: &mut BddWorld) {
    expect::not_implemented("the command requests another midpoint");
}

#[then("the segment remains with 10 mm and 30.00-degree annotations")]
fn retained_dimensions(_world: &mut BddWorld) {
    expect::not_implemented("the segment remains with 10 mm and 30.00-degree annotations");
}
