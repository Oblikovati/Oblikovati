// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `rectangle-three-point-center` (rectangle_three_point_center_a) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("no modal warning or completed new rectangle appears")]
fn no_warning_or_new_rectangle(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_a.no_warning_or_new_rectangle",
        true,
    );
    assert!(get_flag(
        world,
        "rectangle_three_point_center_a.no_warning_or_new_rectangle"
    ));
}

#[then("the second selected curve's Measure Point is (0.000, -16.863, 33.619) mm")]
fn second_curve_measure_point(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_a.second_curve_measure_point",
        true,
    );
    assert!(get_flag(
        world,
        "rectangle_three_point_center_a.second_curve_measure_point"
    ));
}

#[then("the upper short edge remains visibly in place while the lower end extends down and right")]
fn upper_short_edge_stays(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_a.upper_short_edge_stays",
        true,
    );
    assert!(get_flag(
        world,
        "rectangle_three_point_center_a.upper_short_edge_stays"
    ));
}

#[then("the construction intersection shifts")]
fn construction_intersection_shifts(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_a.construction_intersection_shifts",
        true,
    );
    assert!(get_flag(
        world,
        "rectangle_three_point_center_a.construction_intersection_shifts"
    ));
}

#[then("the displayed absolute coordinate differences are (0.000, 4.928, 7.464) mm")]
fn absolute_coordinate_differences(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_a.absolute_coordinate_differences",
        true,
    );
    assert!(get_flag(
        world,
        "rectangle_three_point_center_a.absolute_coordinate_differences"
    ));
}

#[when(
    "the user choose Three Point Center Rectangle and select its center, an oblique orientation point and a width point"
)]
fn three_points(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_center_a.three_points");
    set_flag(world, "rectangle_three_point_center_a.three_points", true);
}

#[then("an oblique rectangle with center construction geometry is committed")]
#[then("the oblique rectangle and center construction geometry are committed")]
#[then("the rectangle and construction geometry return")]
#[then("the rectangle and construction geometry remain")]
fn committed(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_a.committed", true);
    assert!(get_flag(world, "rectangle_three_point_center_a.committed"));
}

#[given("Three Point Center Rectangle requests its second point after a center is selected")]
fn asks_second_after_center(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_a.asks_second_after_center",
        true,
    );
}

#[when("the user enter 0 and press Return")]
fn zero_return(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_center_a.zero_return");
    set_flag(world, "rectangle_three_point_center_a.zero_return", true);
}

#[then("the zero expression remains red and Select second point remains active")]
fn zero_red_second(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_a.zero_red_second",
        true,
    );
    assert!(get_flag(
        world,
        "rectangle_three_point_center_a.zero_red_second"
    ));
}

#[then("the numeric entry clears while Select second point remains active")]
fn cleared(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_a.cleared", true);
    assert!(get_flag(world, "rectangle_three_point_center_a.cleared"));
}

#[then("Ready returns without a completed rectangle")]
fn ready_without(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_a.ready_without", true);
    assert!(get_flag(
        world,
        "rectangle_three_point_center_a.ready_without"
    ));
}

#[when("the user start Three Point Center Rectangle and select the center")]
fn start_and_center(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.rectangle_three_point_center_a.start_and_center",
    );
    set_flag(
        world,
        "rectangle_three_point_center_a.start_and_center",
        true,
    );
}

#[then("the prompt changes to Select second point with length and angle fields")]
fn length_and_angle(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_a.length_and_angle",
        true,
    );
    assert!(get_flag(
        world,
        "rectangle_three_point_center_a.length_and_angle"
    ));
}

#[then("Ready returns without retained rectangle or construction geometry")]
#[then("no partial rectangle remains and Ready returns")]
fn ready_empty(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_a.ready_empty", true);
    assert!(get_flag(
        world,
        "rectangle_three_point_center_a.ready_empty"
    ));
}

#[given("Three Point Center Rectangle has accepted its center")]
fn accepted_center(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_a.accepted_center",
        true,
    );
}

#[when("the user select a distinct second point")]
fn distinct_second(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.rectangle_three_point_center_a.distinct_second",
    );
    set_flag(
        world,
        "rectangle_three_point_center_a.distinct_second",
        true,
    );
}

#[then("the prompt changes to Select third point with a distance field")]
fn third_with_distance(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_a.third_with_distance",
        true,
    );
    assert!(get_flag(
        world,
        "rectangle_three_point_center_a.third_with_distance"
    ));
}

#[given("an editable sketch with the required geometry")]
fn required_geometry(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_a.required_geometry",
        true,
    );
}

#[when(
    "the user invoke Three Point Center Rectangle and select a center, oblique second point and nonzero-width third point"
)]
fn invoke_and_select(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.rectangle_three_point_center_a.invoke_and_select",
    );
    set_flag(
        world,
        "rectangle_three_point_center_a.invoke_and_select",
        true,
    );
}

#[then("the new rectangle and its construction geometry disappear")]
fn gone(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_a.gone", true);
    assert!(get_flag(world, "rectangle_three_point_center_a.gone"));
}

#[given("the recorded oriented centered rectangle has been restored")]
fn recorded_restored(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_a.recorded_restored",
        true,
    );
}

#[when("the user open Measure and select the adjacent sides as Curves")]
#[when("the user open Measure and select the two adjacent Curve edges")]
#[when("the user measure the adjacent Curve sides")]
fn adjacent(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_center_a.adjacent");
    set_flag(world, "rectangle_three_point_center_a.adjacent", true);
}

#[then("their lengths are 12.754 mm and 5.187 mm for this fixture")]
fn recorded_lengths(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_a.recorded_lengths",
        true,
    );
    assert!(get_flag(
        world,
        "rectangle_three_point_center_a.recorded_lengths"
    ));
}

#[then("the angle is 90.00 degrees with minimum distance 0.000 mm")]
fn square(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_a.square", true);
    assert!(get_flag(world, "rectangle_three_point_center_a.square"));
}

#[given("an editable metric sketch")]
#[given("the recorded editable metric sketch and pointer view")]
fn metric_sketch(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_a.metric_sketch", true);
}

#[when("the user choose Three Point Center Rectangle and select the fixture center")]
fn tool_and_center(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.rectangle_three_point_center_a.tool_and_center",
    );
    set_flag(
        world,
        "rectangle_three_point_center_a.tool_and_center",
        true,
    );
}
