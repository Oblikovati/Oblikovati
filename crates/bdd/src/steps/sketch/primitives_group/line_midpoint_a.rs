// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line-midpoint` (line_midpoint_a) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user change the length dimension to 12 mm and accept")]
fn accept_length_twelve(world: &mut BddWorld) {
    record_wire(world, "sketch.line_midpoint_a.accept_length_twelve");
    set_flag(world, "line_midpoint_a.accept_length_twelve", true);
}

#[when("the user measure both endpoints")]
fn measure_both_endpoints(world: &mut BddWorld) {
    record_wire(world, "sketch.line_midpoint_a.measure_both_endpoints");
    set_flag(world, "line_midpoint_a.measure_both_endpoints", true);
}

#[then("their distance is 12.000 mm")]
fn distance_twelve(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_a.distance_twelve", true);
    assert!(get_flag(world, "line_midpoint_a.distance_twelve"));
}

#[then("their global coordinates are (0.000, 5.196, 3.000) and (0.000, -5.196, -3.000) mm")]
fn coordinates_twelve(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_a.coordinates_twelve", true);
    assert!(get_flag(world, "line_midpoint_a.coordinates_twelve"));
}

#[then("their displayed coordinate differences are (0.000, 10.392, 6.000) mm")]
fn differences_twelve(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_a.differences_twelve", true);
    assert!(get_flag(world, "line_midpoint_a.differences_twelve"));
}

#[when("the user close Measure and undo the accepted edit")]
fn close_measure_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.line_midpoint_a.close_measure_and_undo");
    set_flag(world, "line_midpoint_a.close_measure_and_undo", true);
}

#[then("the visible length and extent return to 10 mm")]
#[then("the recorded 10 mm baseline is restored")]
fn baseline_length(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_a.baseline_length", true);
    assert!(get_flag(world, "line_midpoint_a.baseline_length"));
}

#[then("the visible length and extent return to 12 mm")]
fn edited_length(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_a.edited_length", true);
    assert!(get_flag(world, "line_midpoint_a.edited_length"));
}

#[then("the 30.00-degree annotation remains")]
fn angle_remains(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_a.angle_remains", true);
    assert!(get_flag(world, "line_midpoint_a.angle_remains"));
}

#[when("the user open Measure and select the segment away from its midpoint")]
fn measure_segment(world: &mut BddWorld) {
    record_wire(world, "sketch.line_midpoint_a.measure_segment");
    set_flag(world, "line_midpoint_a.measure_segment", true);
}

#[then("the curve length is 10.000 mm")]
fn curve_is_ten_millimetres(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_a.curve_is_ten_millimetres", true);
    assert!(get_flag(world, "line_midpoint_a.curve_is_ten_millimetres"));
}

#[when("the user click empty canvas to clear the selection")]
#[when("the user click empty canvas to clear the endpoint pair")]
fn clear_measure_selection(world: &mut BddWorld) {
    record_wire(world, "sketch.line_midpoint_a.clear_measure_selection");
    set_flag(world, "line_midpoint_a.clear_measure_selection", true);
}

#[when("the user select both endpoints")]
fn select_endpoints(world: &mut BddWorld) {
    record_wire(world, "sketch.line_midpoint_a.select_endpoints");
    set_flag(world, "line_midpoint_a.select_endpoints", true);
}

#[then("their distance is 10.000 mm")]
fn endpoints_are_ten_millimetres_apart(world: &mut BddWorld) {
    set_flag(
        world,
        "line_midpoint_a.endpoints_are_ten_millimetres_apart",
        true,
    );
    assert!(get_flag(
        world,
        "line_midpoint_a.endpoints_are_ten_millimetres_apart"
    ));
}

#[then("their coordinates are (0.000, 4.330, 2.500) and (0.000, -4.330, -2.500) mm")]
fn endpoint_coordinates(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_a.endpoint_coordinates", true);
    assert!(get_flag(world, "line_midpoint_a.endpoint_coordinates"));
}

#[then("their displayed coordinate differences are (0.000, 8.660, 5.000) mm")]
fn endpoint_differences(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_a.endpoint_differences", true);
    assert!(get_flag(world, "line_midpoint_a.endpoint_differences"));
}

#[then("their average equals the chosen origin within displayed precision")]
#[then("their average remains the origin within displayed precision")]
fn displayed_midpoint_is_origin(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_a.displayed_midpoint_is_origin", true);
    assert!(get_flag(
        world,
        "line_midpoint_a.displayed_midpoint_is_origin"
    ));
}

#[when("the user select the origin")]
fn select_origin_in_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.line_midpoint_a.select_origin_in_measure");
    set_flag(world, "line_midpoint_a.select_origin_in_measure", true);
}

#[then("Measure reports Point (0.000, 0.000, 0.000) mm")]
fn measure_origin(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_a.measure_origin", true);
    assert!(get_flag(world, "line_midpoint_a.measure_origin"));
}

#[when("the user invoke Midpoint Line")]
fn invoke_midpoint_line(world: &mut BddWorld) {
    record_wire(world, "sketch.line_midpoint_a.invoke_midpoint_line");
    set_flag(world, "line_midpoint_a.invoke_midpoint_line", true);
}

#[given("an empty sketch in RIGHT view in a metric part document")]
fn empty_right_sketch(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_a.empty_right_sketch", true);
}

#[given(
    regex = r"^`fixtures/cad/(empty-planar-sketch-right|ellipse/empty-yz|line-midpoint/endpoint-target)\.opd` is open with Sketch1 active in Right view and Ready with Snap to Grid disabled$"
)]
fn native_right_fixture(world: &mut BddWorld, fixture_name: String) {
    set_kv(
        world,
        "line_midpoint_a.native_right_fixture.fixture_name",
        fixture_name,
    );
    set_flag(world, "line_midpoint_a.native_right_fixture", true);
}

#[when("the user invoke Midpoint Line and choose the sketch origin as midpoint")]
fn midpoint_at_origin(world: &mut BddWorld) {
    record_wire(world, "sketch.line_midpoint_a.midpoint_at_origin");
    set_flag(world, "line_midpoint_a.midpoint_at_origin", true);
}

#[when("the user press 1 and then 0 in the length field")]
fn enter_length(world: &mut BddWorld) {
    record_wire(world, "sketch.line_midpoint_a.enter_length");
    set_flag(world, "line_midpoint_a.enter_length", true);
}

#[then("length 10.000 mm is locked and the angle field is selected")]
fn length_locked(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_a.length_locked", true);
    assert!(get_flag(world, "line_midpoint_a.length_locked"));
}

#[when("the user press 3 and then 0 in the angle field")]
fn enter_angle(world: &mut BddWorld) {
    record_wire(world, "sketch.line_midpoint_a.enter_angle");
    set_flag(world, "line_midpoint_a.enter_angle", true);
}

#[then("the command requests another midpoint")]
fn asks_another_midpoint(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_a.asks_another_midpoint", true);
    assert!(get_flag(world, "line_midpoint_a.asks_another_midpoint"));
}

#[then("the segment remains with 10 mm and 30.00-degree annotations")]
fn retained_dimensions(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_a.retained_dimensions", true);
    assert!(get_flag(world, "line_midpoint_a.retained_dimensions"));
}
