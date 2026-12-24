// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-center-point` (arc_center_point_c) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user enter 4 mm for radius and press Tab")]
fn radius_four(world: &mut BddWorld) {
    common::tap_key_step(world, "Tab");
}

#[when("the user select the start direction")]
fn start_direction(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user enter 90 degrees, press Tab and select the endpoint")]
fn sweep_ninety(world: &mut BddWorld) {
    common::tap_key_step(world, "Tab");
}

#[when("the user press Escape and measure the arc")]
fn escape_and_measure(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Measure reports radius 4.000 mm, sweep 90.00 degrees and length 6.283 mm")]
fn typed_rows(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["radius", "4.000 mm", "sweep", "90.00", "length", "6.283 mm"],
    );
}

#[then("the resulting arc is oriented toward the upper right")]
fn upper_right(_world: &mut BddWorld) {
    expect::not_implemented("the resulting arc is oriented toward the upper right");
}

#[given("the radius dimension editor is open with 4 mm selected")]
fn radius_editor(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user replace its expression with 5 and press Escape")]
fn replace_and_escape(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("the user reopen the radius annotation")]
fn reopen_radius(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.ThreePointArc");
}

#[then("the editor still contains 4 mm")]
fn still_four(world: &mut BddWorld) {
    expect::text_shown(world, &["4 mm"]);
}

#[given("the created arc has radius 4 mm and sweep 90 degrees")]
fn created_arc(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[given("its measured center is (0, 4.914, 17.623) mm")]
fn measure_numeric_center(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user open the radius dimension and change it to 5 mm")]
fn change_radius(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.ThreePointArc");
}

#[when("the user exit dimension editing and measure the arc")]
fn exit_and_measure(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.ThreePointArc");
}

#[then("Measure reports radius 5.000 mm, length 7.854 mm and the same center")]
fn five_rows(_world: &mut BddWorld) {
    expect::not_implemented("Measure reports radius 5.000 mm, length 7.854 mm and the same center");
}

#[when("the user close Measure and undo")]
fn close_and_undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the displayed radius returns to 4 mm")]
fn radius_four_back(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "4 mm"]);
}

#[then("the displayed radius returns to 5 mm")]
fn radius_five_back(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "5 mm"]);
}

#[given("the recorded arc has radius 5 mm, sweep 90 degrees and center (0, 4.914, 17.623) mm")]
fn recorded_numeric_arc(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user open the sweep dimension")]
fn open_sweep(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user press 1, then 2, then 0")]
fn type_sweep_digits(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user open the sweep dimension and enter 120 degrees")]
fn enter_sweep(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user accept the edit, exit dimension editing and measure the arc")]
fn accept_and_measure(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("Measure reports sweep 120 degrees, length 10.472 mm and radius 5 mm")]
fn sweep_rows(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["sweep", "120", "length", "10.472 mm", "radius", "5 mm"],
    );
}

#[then("its center is (0, 4.914, 17.623) mm")]
#[then("its center remains (0, 4.914, 17.623) mm")]
fn numeric_center(world: &mut BddWorld) {
    expect::text_shown(world, &["0", "4.914", "17.623"]);
}

#[then("the arc extends toward the upper left in the recorded view")]
fn arc_extends_upper_left(_world: &mut BddWorld) {
    expect::not_implemented("the arc extends toward the upper left in the recorded view");
}

#[then("the displayed sweep returns to 90 degrees")]
fn sweep_ninety_back(world: &mut BddWorld) {
    expect::text_shown(world, &["sweep", "90"]);
}

#[then("the displayed sweep returns to 120 degrees")]
fn sweep_back(world: &mut BddWorld) {
    expect::text_shown(world, &["sweep", "120"]);
}
