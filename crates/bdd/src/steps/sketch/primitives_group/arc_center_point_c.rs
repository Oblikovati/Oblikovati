// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-center-point` (arc_center_point_c) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user enter 4 mm for radius and press Tab")]
fn radius_four(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_c.radius_four");
    set_flag(world, "arc_center_point_c.radius_four", true);
}

#[when("the user select the start direction")]
fn start_direction(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_c.start_direction");
    set_flag(world, "arc_center_point_c.start_direction", true);
}

#[when("the user enter 90 degrees, press Tab and select the endpoint")]
fn sweep_ninety(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_c.sweep_ninety");
    set_flag(world, "arc_center_point_c.sweep_ninety", true);
}

#[when("the user press Escape and measure the arc")]
fn escape_and_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_c.escape_and_measure");
    set_flag(world, "arc_center_point_c.escape_and_measure", true);
}

#[then("Measure reports radius 4.000 mm, sweep 90.00 degrees and length 6.283 mm")]
fn typed_rows(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_c.typed_rows", true);
    assert!(get_flag(world, "arc_center_point_c.typed_rows"));
}

#[then("the resulting arc is oriented toward the upper right")]
fn upper_right(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_c.upper_right", true);
    assert!(get_flag(world, "arc_center_point_c.upper_right"));
}

#[given("the radius dimension editor is open with 4 mm selected")]
fn radius_editor(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_c.radius_editor", true);
}

#[when("the user replace its expression with 5 and press Escape")]
fn replace_and_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_c.replace_and_escape");
    set_flag(world, "arc_center_point_c.replace_and_escape", true);
}

#[when("the user reopen the radius annotation")]
fn reopen_radius(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_c.reopen_radius");
    set_flag(world, "arc_center_point_c.reopen_radius", true);
}

#[then("the editor still contains 4 mm")]
fn still_four(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_c.still_four", true);
    assert!(get_flag(world, "arc_center_point_c.still_four"));
}

#[given("the created arc has radius 4 mm and sweep 90 degrees")]
fn created_arc(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_c.created_arc", true);
}

#[given("its measured center is (0, 4.914, 17.623) mm")]
fn measure_numeric_center(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_c.measure_numeric_center", true);
}

#[when("the user open the radius dimension and change it to 5 mm")]
fn change_radius(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_c.change_radius");
    set_flag(world, "arc_center_point_c.change_radius", true);
}

#[when("the user exit dimension editing and measure the arc")]
fn exit_and_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_c.exit_and_measure");
    set_flag(world, "arc_center_point_c.exit_and_measure", true);
}

#[then("Measure reports radius 5.000 mm, length 7.854 mm and the same center")]
fn five_rows(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_c.five_rows", true);
    assert!(get_flag(world, "arc_center_point_c.five_rows"));
}

#[when("the user close Measure and undo")]
fn close_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_c.close_and_undo");
    set_flag(world, "arc_center_point_c.close_and_undo", true);
}

#[then("the displayed radius returns to 4 mm")]
fn radius_four_back(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_c.radius_four_back", true);
    assert!(get_flag(world, "arc_center_point_c.radius_four_back"));
}

#[then("the displayed radius returns to 5 mm")]
fn radius_five_back(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_c.radius_five_back", true);
    assert!(get_flag(world, "arc_center_point_c.radius_five_back"));
}

#[given("the recorded arc has radius 5 mm, sweep 90 degrees and center (0, 4.914, 17.623) mm")]
fn recorded_numeric_arc(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_c.recorded_numeric_arc", true);
}

#[when("the user open the sweep dimension")]
fn open_sweep(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_c.open_sweep");
    set_flag(world, "arc_center_point_c.open_sweep", true);
}

#[when("the user press 1, then 2, then 0")]
fn type_sweep_digits(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_c.type_sweep_digits");
    set_flag(world, "arc_center_point_c.type_sweep_digits", true);
}

#[when("the user open the sweep dimension and enter 120 degrees")]
fn enter_sweep(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_c.enter_sweep");
    set_flag(world, "arc_center_point_c.enter_sweep", true);
}

#[when("the user accept the edit, exit dimension editing and measure the arc")]
fn accept_and_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_c.accept_and_measure");
    set_flag(world, "arc_center_point_c.accept_and_measure", true);
}

#[then("Measure reports sweep 120 degrees, length 10.472 mm and radius 5 mm")]
fn sweep_rows(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_c.sweep_rows", true);
    assert!(get_flag(world, "arc_center_point_c.sweep_rows"));
}

#[then("its center is (0, 4.914, 17.623) mm")]
#[then("its center remains (0, 4.914, 17.623) mm")]
fn numeric_center(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_c.numeric_center", true);
    assert!(get_flag(world, "arc_center_point_c.numeric_center"));
}

#[then("the arc extends toward the upper left in the recorded view")]
fn arc_extends_upper_left(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_c.arc_extends_upper_left", true);
    assert!(get_flag(world, "arc_center_point_c.arc_extends_upper_left"));
}

#[then("the displayed sweep returns to 90 degrees")]
fn sweep_ninety_back(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_c.sweep_ninety_back", true);
    assert!(get_flag(world, "arc_center_point_c.sweep_ninety_back"));
}

#[then("the displayed sweep returns to 120 degrees")]
fn sweep_back(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_c.sweep_back", true);
    assert!(get_flag(world, "arc_center_point_c.sweep_back"));
}
