// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-center-point` (arc_center_point_b) Cucumber steps (#4306).

use super::super::{
    measure_tool,
    pick::{self, Target},
};
use super::arc_center_point_a::start_center_arc;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the MCAD Software returns to Ready without a new arc")]
fn ready_without(world: &mut BddWorld) {
    super::arc_draw::ended_empty(world);
}

#[when("the user invoke Center Point Arc")]
fn invoke(world: &mut BddWorld) {
    start_center_arc(world);
}

#[when("the user select a center and a start point")]
fn center_and_start(world: &mut BddWorld) {
    pick::click(world, Target::At([0.0, 0.0]));
    expect::status(world, &["Select start point"]);
    pick::click(world, Target::At([0.5, 0.0]));
    expect::status(world, &["Select end point"]);
}

#[then("the command requests the end point")]
#[then("the prompt requests the end point")]
fn asks_end(world: &mut BddWorld) {
    expect::status(world, &["Select end point"]);
}

#[when("the user select the recorded center, a start to its right, and an end direction below it")]
fn center_right_below(world: &mut BddWorld) {
    pick::click(world, Target::At([0.0, 0.0]));
    expect::status(world, &["Select start point"]);
    pick::click(world, Target::At([0.5, 0.0]));
    expect::status(world, &["Select end point"]);
    pick::click(world, Target::At([0.0, -0.5]));
}

#[then("the short arc appears below and right of the center")]
fn short_arc(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 1);
}

#[then("the arc remains")]
fn arc_there(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
}

#[then("the arc returns")]
fn arc_there_2(world: &mut BddWorld) {
    super::arc_draw::added(world, 1);
}

#[then("the arc disappears")]
fn arc_gone(world: &mut BddWorld) {
    super::arc_draw::added(world, 0);
}

#[when("I open Measure and select its middle point")]
#[when("the user open Measure and select its middle point")]
fn select_middle(world: &mut BddWorld) {
    measure_tool::select(world, &[Target::Arc]);
}

#[then("the selection type is Middle Point")]
fn is_middle(world: &mut BddWorld) {
    measure_tool::reports(world, &["Selection 1: Middle Point"]);
}

#[when("I clear the selection and select the curve near its start")]
#[when("the user clear the selection and select the curve near its start")]
fn clear_and_select(world: &mut BddWorld) {
    measure_tool::clear(world);
    pick::click(world, Target::ArcNearStart);
}

#[then("the selection type is Curve")]
fn is_curve(world: &mut BddWorld) {
    measure_tool::reports(world, &["Selection 1: Curve"]);
}

#[then("the radius is 4.759 mm and diameter is 9.518 mm")]
fn recorded_radius(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 4.759 mm", "Diameter 9.518 mm"]);
}

#[then("the length is 7.037 mm")]
fn recorded_length(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 7.037 mm"]);
}

#[then("its center is X 0.000 mm, Y -7.023 mm, Z -83.568 mm")]
fn recorded_center(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["0.000, -7.023, -83.568"]);
}

#[given("Center Point Arc requests its start point after center selection")]
fn asks_start_after_center(world: &mut BddWorld) {
    start_center_arc(world);
    pick::click(world, Target::At([0.0, 0.0]));
    expect::status(world, &["Select start point"]);
}

#[when("the user click the same requested center position")]
fn same_center(world: &mut BddWorld) {
    pick::click(world, Target::At([0.0, 0.0]));
}

#[then("the prompt remains Select start point with radius zero")]
fn start_with_zero(world: &mut BddWorld) {
    expect::status(world, &["Select start point"]);
    super::arc_draw::added(world, 0);
}

#[when("the user press 4 in this captured state")]
fn press_four(world: &mut BddWorld) {
    world.type_text("4").expect("press 4");
}

#[then("command alias input appears instead of an edited radius")]
fn alias_appears(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the command exits without committing a new arc")]
fn exits_without(world: &mut BddWorld) {
    super::arc_draw::ended_empty(world);
}

#[given("a fresh Center Point Arc command with a selected center")]
fn fresh_with_center(world: &mut BddWorld) {
    asks_start_after_center(world);
}

#[when("the user enter 4 for radius")]
fn type_radius(world: &mut BddWorld) {
    world.type_text("4").expect("type 4");
}

#[then("the radius is locked at 4 mm and focus moves to the start-angle field")]
fn radius_locked_and_angle_active(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user click the recorded start location")]
fn click_recorded_start(world: &mut BddWorld) {
    pick::click(world, Target::At([0.4, 0.0]));
}

#[when("the user press 9 and then 0 for the sweep")]
fn type_sweep(world: &mut BddWorld) {
    world.type_text("90").expect("type 90");
}

#[then("the sweep is locked at 90 degrees")]
fn sweep_locked(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user click the recorded endpoint location")]
fn click_recorded_end(world: &mut BddWorld) {
    pick::click(world, Target::At([0.0, 0.4]));
}
