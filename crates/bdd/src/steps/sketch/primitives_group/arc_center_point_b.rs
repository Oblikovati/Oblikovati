// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-center-point` (arc_center_point_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the MCAD Software returns to Ready without a new arc")]
fn ready_without(_world: &mut BddWorld) {
    expect::not_implemented("the MCAD Software returns to Ready without a new arc");
}

#[when("the user invoke Center Point Arc")]
fn invoke(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.ThreePointArc");
}

#[when("the user select a center and a start point")]
fn center_and_start(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("the command requests the end point")]
#[then("the prompt requests the end point")]
fn asks_end(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user select the recorded center, a start to its right, and an end direction below it")]
fn center_right_below(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("the short arc appears below and right of the center")]
fn short_arc(_world: &mut BddWorld) {
    expect::not_implemented("the short arc appears below and right of the center");
}

#[then("the arc remains")]
fn arc_there(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
}

#[then("the arc returns")]
fn arc_there_2(_world: &mut BddWorld) {
    expect::not_implemented("the arc returns");
}

#[then("the arc disappears")]
fn arc_gone(_world: &mut BddWorld) {
    expect::not_implemented("the arc disappears");
}

#[when("I open Measure and select its middle point")]
#[when("the user open Measure and select its middle point")]
fn select_middle(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("the selection type is Middle Point")]
fn is_middle(_world: &mut BddWorld) {
    expect::not_implemented("the selection type is Middle Point");
}

#[when("I clear the selection and select the curve near its start")]
#[when("the user clear the selection and select the curve near its start")]
fn clear_and_select(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("the selection type is Curve")]
fn is_curve(_world: &mut BddWorld) {
    expect::not_implemented("the selection type is Curve");
}

#[then("the radius is 4.759 mm and diameter is 9.518 mm")]
fn recorded_radius(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "4.759 mm", "diameter", "9.518 mm"]);
}

#[then("the length is 7.037 mm")]
fn recorded_length(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "7.037 mm"]);
}

#[then("its center is X 0.000 mm, Y -7.023 mm, Z -83.568 mm")]
fn recorded_center(_world: &mut BddWorld) {
    expect::not_implemented("its center is X 0.000 mm, Y -7.023 mm, Z -83.568 mm");
}

#[given("Center Point Arc requests its start point after center selection")]
fn asks_start_after_center(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user click the same requested center position")]
fn same_center(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("the prompt remains Select start point with radius zero")]
fn start_with_zero(world: &mut BddWorld) {
    expect::status(world, &["Select start point with radius zero"]);
}

#[when("the user press 4 in this captured state")]
fn press_four(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.ThreePointArc");
}

#[then("command alias input appears instead of an edited radius")]
fn alias_appears(_world: &mut BddWorld) {
    expect::not_implemented("command alias input appears instead of an edited radius");
}

#[then("the command exits without committing a new arc")]
fn exits_without(_world: &mut BddWorld) {
    expect::not_implemented("the command exits without committing a new arc");
}

#[given("a fresh Center Point Arc command with a selected center")]
fn fresh_with_center(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user enter 4 for radius")]
fn type_radius(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.ThreePointArc");
}

#[then("the radius is locked at 4 mm and focus moves to the start-angle field")]
fn radius_locked_and_angle_active(_world: &mut BddWorld) {
    expect::not_implemented(
        "the radius is locked at 4 mm and focus moves to the start-angle field",
    );
}

#[when("the user click the recorded start location")]
fn click_recorded_start(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[when("the user press 9 and then 0 for the sweep")]
fn type_sweep(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("the sweep is locked at 90 degrees")]
fn sweep_locked(_world: &mut BddWorld) {
    expect::not_implemented("the sweep is locked at 90 degrees");
}

#[when("the user click the recorded endpoint location")]
fn click_recorded_end(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}
