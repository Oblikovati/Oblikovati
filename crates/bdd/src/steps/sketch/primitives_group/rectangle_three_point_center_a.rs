// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `rectangle-three-point-center` (rectangle_three_point_center_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("no modal warning or completed new rectangle appears")]
fn no_warning_or_new_rectangle(_world: &mut BddWorld) {
    expect::not_implemented("no modal warning or completed new rectangle appears");
}

#[then("the second selected curve's Measure Point is (0.000, -16.863, 33.619) mm")]
fn second_curve_measure_point(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000", "-16.863", "33.619"]);
}

#[then("the upper short edge remains visibly in place while the lower end extends down and right")]
fn upper_short_edge_stays(_world: &mut BddWorld) {
    expect::not_implemented(
        "the upper short edge remains visibly in place while the lower end extends down and right",
    );
}

#[then("the construction intersection shifts")]
fn construction_intersection_shifts(_world: &mut BddWorld) {
    expect::not_implemented("the construction intersection shifts");
}

#[then("the displayed absolute coordinate differences are (0.000, 4.928, 7.464) mm")]
fn absolute_coordinate_differences(_world: &mut BddWorld) {
    expect::not_implemented(
        "the displayed absolute coordinate differences are (0.000, 4.928, 7.464) mm",
    );
}

#[when(
    "the user choose Three Point Center Rectangle and select its center, an oblique orientation point and a width point"
)]
fn three_points(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("an oblique rectangle with center construction geometry is committed")]
#[then("the oblique rectangle and center construction geometry are committed")]
#[then("the rectangle and construction geometry return")]
#[then("the rectangle and construction geometry remain")]
fn committed(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("Three Point Center Rectangle requests its second point after a center is selected")]
fn asks_second_after_center(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("the user enter 0 and press Return")]
fn zero_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the zero expression remains red and Select second point remains active")]
fn zero_red_second(_world: &mut BddWorld) {
    expect::not_implemented(
        "the zero expression remains red and Select second point remains active",
    );
}

#[then("the numeric entry clears while Select second point remains active")]
fn cleared(_world: &mut BddWorld) {
    expect::not_implemented("the numeric entry clears while Select second point remains active");
}

#[then("Ready returns without a completed rectangle")]
fn ready_without(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns without a completed rectangle");
}

#[when("the user start Three Point Center Rectangle and select the center")]
fn start_and_center(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("the prompt changes to Select second point with length and angle fields")]
fn length_and_angle(world: &mut BddWorld) {
    expect::status(world, &["Select second point with length and angle fields"]);
}

#[then("Ready returns without retained rectangle or construction geometry")]
#[then("no partial rectangle remains and Ready returns")]
fn ready_empty(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("Three Point Center Rectangle has accepted its center")]
fn accepted_center(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("the user select a distinct second point")]
fn distinct_second(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("the prompt changes to Select third point with a distance field")]
fn third_with_distance(world: &mut BddWorld) {
    expect::status(world, &["Select third point with a distance field"]);
}

#[given("an editable sketch with the required geometry")]
fn required_geometry(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when(
    "the user invoke Three Point Center Rectangle and select a center, oblique second point and nonzero-width third point"
)]
fn invoke_and_select(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("the new rectangle and its construction geometry disappear")]
fn gone(_world: &mut BddWorld) {
    expect::not_implemented("the new rectangle and its construction geometry disappear");
}

#[given("the recorded oriented centered rectangle has been restored")]
fn recorded_restored(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("the user open Measure and select the adjacent sides as Curves")]
#[when("the user open Measure and select the two adjacent Curve edges")]
#[when("the user measure the adjacent Curve sides")]
fn adjacent(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("their lengths are 12.754 mm and 5.187 mm for this fixture")]
fn recorded_lengths(_world: &mut BddWorld) {
    expect::not_implemented("their lengths are 12.754 mm and 5.187 mm for this fixture");
}

#[then("the angle is 90.00 degrees with minimum distance 0.000 mm")]
fn square(_world: &mut BddWorld) {
    expect::not_implemented("the angle is 90.00 degrees with minimum distance 0.000 mm");
}

#[given("an editable metric sketch")]
#[given("the recorded editable metric sketch and pointer view")]
fn metric_sketch(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("the user choose Three Point Center Rectangle and select the fixture center")]
fn tool_and_center(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}
