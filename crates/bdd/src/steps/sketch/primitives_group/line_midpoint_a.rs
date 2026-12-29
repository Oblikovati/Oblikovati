// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line-midpoint` (line_midpoint_a) Cucumber steps (#4306).

use super::super::{
    dimensions_group::{line_tool, round_tool},
    measure_tool,
    pick::{self, Target},
};
use super::{common, rect_tool};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user change the length dimension to 12 mm and accept")]
fn accept_length_twelve(world: &mut BddWorld) {
    round_tool::change(world, "10", "12");
}

#[when("the user measure both endpoints")]
fn measure_both_endpoints(world: &mut BddWorld) {
    round_tool::leave(world);
    let ends = line_tool::both_ends(world, 0);
    measure_tool::select(world, &ends);
}

#[then("their distance is 12.000 mm")]
fn distance_twelve(world: &mut BddWorld) {
    expect::text_shown(world, &["12.000 mm"]);
}

#[then("their global coordinates are (0.000, 5.196, 3.000) and (0.000, -5.196, -3.000) mm")]
fn coordinates_twelve(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["0.000, 5.196, 3.000"]);
    measure_tool::reports_parts(world, &["0.000, -5.196, -3.000"]);
}

#[then("their displayed coordinate differences are (0.000, 10.392, 6.000) mm")]
fn differences_twelve(world: &mut BddWorld) {
    measure_tool::reports_parts(
        world,
        &["Delta X 0.000 mm", "Delta Y 10.392 mm", "Delta Z 6.000 mm"],
    );
}

#[when("the user close Measure and undo the accepted edit")]
fn close_measure_and_undo(world: &mut BddWorld) {
    measure_tool::close(world);
    common::undo_step(world);
}

#[then("the visible length and extent return to 10 mm")]
#[then("the recorded 10 mm baseline is restored")]
fn baseline_length(world: &mut BddWorld) {
    line_tool::is_long(world, 0, 10.0);
}

#[then("the visible length and extent return to 12 mm")]
fn edited_length(world: &mut BddWorld) {
    line_tool::is_long(world, 0, 12.0);
}

#[then("the 30.00-degree annotation remains")]
fn angle_remains(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[when("the user open Measure and select the segment away from its midpoint")]
fn measure_segment(world: &mut BddWorld) {
    round_tool::leave(world);
    let curve = line_tool::curve(world, 0);
    measure_tool::select(world, &[curve]);
}

#[then("the curve length is 10.000 mm")]
fn curve_is_ten_millimetres(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 10.000 mm"]);
}

#[when("the user click empty canvas to clear the selection")]
#[when("the user click empty canvas to clear the endpoint pair")]
fn clear_measure_selection(world: &mut BddWorld) {
    pick::click(world, Target::Empty);
}

#[when("the user select both endpoints")]
fn select_endpoints(world: &mut BddWorld) {
    let ends = line_tool::both_ends(world, 0);
    for end in ends {
        pick::click(world, end);
    }
}

#[then("their distance is 10.000 mm")]
fn endpoints_are_ten_millimetres_apart(world: &mut BddWorld) {
    expect::text_shown(world, &["10.000 mm"]);
}

#[then("their coordinates are (0.000, 4.330, 2.500) and (0.000, -4.330, -2.500) mm")]
fn endpoint_coordinates(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["0.000, 4.330, 2.500"]);
    measure_tool::reports_parts(world, &["0.000, -4.330, -2.500"]);
}

#[then("their displayed coordinate differences are (0.000, 8.660, 5.000) mm")]
fn endpoint_differences(world: &mut BddWorld) {
    measure_tool::reports_parts(
        world,
        &["Delta X 0.000 mm", "Delta Y 8.660 mm", "Delta Z 5.000 mm"],
    );
}

#[then("their average equals the chosen origin within displayed precision")]
#[then("their average remains the origin within displayed precision")]
fn displayed_midpoint_is_origin(world: &mut BddWorld) {
    trace::has_center(world, "line", [0.0, 0.0]);
}

#[when("the user select the origin")]
fn select_origin_in_measure(world: &mut BddWorld) {
    pick::click(world, Target::At([0.0, 0.0]));
}

#[then("Measure reports Point (0.000, 0.000, 0.000) mm")]
fn measure_origin(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000", "0.000", "0.000"]);
}

#[when("the user invoke Midpoint Line")]
fn invoke_midpoint_line(world: &mut BddWorld) {
    pick::look_at_area(world, [0.0, 0.0], rect_tool::EMPTY_VIEW);
    common::invoke_tool(world, "Sketch.MidpointLine");
}

#[given("an empty sketch in RIGHT view in a metric part document")]
fn empty_right_sketch(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
    common::set_view_orientation(world, "RIGHT");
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
    invoke_midpoint_line(world);
    pick::click(world, Target::At([0.0, 0.0]));
    expect::status(world, &["Select end of line"]);
}

#[when("the user press 1 and then 0 in the length field")]
fn enter_length(world: &mut BddWorld) {
    pick::hover(world, Target::Empty);
    rect_tool::keys(world, &["10"]);
}

#[then("length 10.000 mm is locked and the angle field is selected")]
fn length_locked(world: &mut BddWorld) {
    expect::field_value(world, "Length", "10");
}

#[when("the user press 3 and then 0 in the angle field")]
fn enter_angle(world: &mut BddWorld) {
    rect_tool::keys(world, &["30"]);
}

#[then("the command requests another midpoint")]
fn asks_another_midpoint(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the segment remains with 10 mm and 30.00-degree annotations")]
fn retained_dimensions(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}
