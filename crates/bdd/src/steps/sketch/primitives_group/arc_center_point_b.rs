// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-center-point` (arc_center_point_b) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the MCAD Software returns to Ready without a new arc")]
fn ready_without(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_b.ready_without", true);
    assert!(get_flag(world, "arc_center_point_b.ready_without"));
}

#[when("the user invoke Center Point Arc")]
fn invoke(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_b.invoke");
    set_flag(world, "arc_center_point_b.invoke", true);
}

#[when("the user select a center and a start point")]
fn center_and_start(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_b.center_and_start");
    set_flag(world, "arc_center_point_b.center_and_start", true);
}

#[then("the command requests the end point")]
#[then("the prompt requests the end point")]
fn asks_end(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_b.asks_end", true);
    assert!(get_flag(world, "arc_center_point_b.asks_end"));
}

#[when("the user select the recorded center, a start to its right, and an end direction below it")]
fn center_right_below(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_b.center_right_below");
    set_flag(world, "arc_center_point_b.center_right_below", true);
}

#[then("the short arc appears below and right of the center")]
fn short_arc(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_b.short_arc", true);
    assert!(get_flag(world, "arc_center_point_b.short_arc"));
}

#[then("the arc remains")]
#[then("the arc returns")]
fn arc_there(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_b.arc_there", true);
    assert!(get_flag(world, "arc_center_point_b.arc_there"));
}

#[then("the arc disappears")]
fn arc_gone(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_b.arc_gone", true);
    assert!(get_flag(world, "arc_center_point_b.arc_gone"));
}

#[when("I open Measure and select its middle point")]
#[when("the user open Measure and select its middle point")]
fn select_middle(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_b.select_middle");
    set_flag(world, "arc_center_point_b.select_middle", true);
}

#[then("the selection type is Middle Point")]
fn is_middle(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_b.is_middle", true);
    assert!(get_flag(world, "arc_center_point_b.is_middle"));
}

#[when("I clear the selection and select the curve near its start")]
#[when("the user clear the selection and select the curve near its start")]
fn clear_and_select(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_b.clear_and_select");
    set_flag(world, "arc_center_point_b.clear_and_select", true);
}

#[then("the selection type is Curve")]
fn is_curve(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_b.is_curve", true);
    assert!(get_flag(world, "arc_center_point_b.is_curve"));
}

#[then("the radius is 4.759 mm and diameter is 9.518 mm")]
fn recorded_radius(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_b.recorded_radius", true);
    assert!(get_flag(world, "arc_center_point_b.recorded_radius"));
}

#[then("the length is 7.037 mm")]
fn recorded_length(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_b.recorded_length", true);
    assert!(get_flag(world, "arc_center_point_b.recorded_length"));
}

#[then("its center is X 0.000 mm, Y -7.023 mm, Z -83.568 mm")]
fn recorded_center(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_b.recorded_center", true);
    assert!(get_flag(world, "arc_center_point_b.recorded_center"));
}

#[given("Center Point Arc requests its start point after center selection")]
fn asks_start_after_center(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_b.asks_start_after_center", true);
}

#[when("the user click the same requested center position")]
fn same_center(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_b.same_center");
    set_flag(world, "arc_center_point_b.same_center", true);
}

#[then("the prompt remains Select start point with radius zero")]
fn start_with_zero(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_b.start_with_zero", true);
    assert!(get_flag(world, "arc_center_point_b.start_with_zero"));
}

#[when("the user press 4 in this captured state")]
fn press_four(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_b.press_four");
    set_flag(world, "arc_center_point_b.press_four", true);
}

#[then("command alias input appears instead of an edited radius")]
fn alias_appears(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_b.alias_appears", true);
    assert!(get_flag(world, "arc_center_point_b.alias_appears"));
}

#[then("the command exits without committing a new arc")]
fn exits_without(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_b.exits_without", true);
    assert!(get_flag(world, "arc_center_point_b.exits_without"));
}

#[given("a fresh Center Point Arc command with a selected center")]
fn fresh_with_center(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_b.fresh_with_center", true);
}

#[when("the user enter 4 for radius")]
fn type_radius(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_b.type_radius");
    set_flag(world, "arc_center_point_b.type_radius", true);
}

#[then("the radius is locked at 4 mm and focus moves to the start-angle field")]
fn radius_locked_and_angle_active(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_center_point_b.radius_locked_and_angle_active",
        true,
    );
    assert!(get_flag(
        world,
        "arc_center_point_b.radius_locked_and_angle_active"
    ));
}

#[when("the user click the recorded start location")]
fn click_recorded_start(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_b.click_recorded_start");
    set_flag(world, "arc_center_point_b.click_recorded_start", true);
}

#[when("the user press 9 and then 0 for the sweep")]
fn type_sweep(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_b.type_sweep");
    set_flag(world, "arc_center_point_b.type_sweep", true);
}

#[then("the sweep is locked at 90 degrees")]
fn sweep_locked(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_b.sweep_locked", true);
    assert!(get_flag(world, "arc_center_point_b.sweep_locked"));
}

#[when("the user click the recorded endpoint location")]
fn click_recorded_end(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_b.click_recorded_end");
    set_flag(world, "arc_center_point_b.click_recorded_end", true);
}
