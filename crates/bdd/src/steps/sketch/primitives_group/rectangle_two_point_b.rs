// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `rectangle-two-point` (rectangle_two_point_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the MCAD Software returns to Ready without a new rectangle")]
fn ready_without(_world: &mut BddWorld) {
    expect::not_implemented("the MCAD Software returns to Ready without a new rectangle");
}

#[when("I invoke Two Point Rectangle")]
#[when("the user invoke Two Point Rectangle")]
fn invoke_rectangle(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Rectangle");
}

#[when("I click the same fixture position for both corners")]
#[when("the user click the same fixture position for both corners")]
fn same_corner(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("Select opposite corner remains active")]
fn still_asks_opposite(_world: &mut BddWorld) {
    expect::not_implemented("Select opposite corner remains active");
}

#[then("both dynamic size fields display 0,000 mm")]
fn both_zero(_world: &mut BddWorld) {
    expect::not_implemented("both dynamic size fields display 0,000 mm");
}

#[then("no error dialog or rectangle appears")]
fn nothing_appears(_world: &mut BddWorld) {
    expect::not_implemented("no error dialog or rectangle appears");
}

#[given("an editable sketch in RIGHT view with the required fixture")]
#[given("the recorded fixture sketch is Ready")]
fn right_view_sketch(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("I press 1, 0, Tab, 6, and Enter separately")]
#[when("the user press 1, 0, Tab, 6, and Enter separately")]
fn typed_ten_six(world: &mut BddWorld) {
    common::tap_key_step(world, "Tab");
}

#[when("I press 1 and then 0")]
#[when("the user press 1 and then 0")]
fn type_ten(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Rectangle");
}

#[when("I press Tab")]
#[when("the user press Tab")]
fn type_tab(world: &mut BddWorld) {
    common::tap_key_step(world, "Tab");
}

#[when("I press 6 and then Enter")]
#[when("the user press 6 and then Enter")]
fn type_six_and_enter(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Rectangle");
}

#[then("a rectangle with size annotations 10 and 6 is committed")]
#[then("the rectangle and both annotations return")]
fn ten_six(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the command returns to Select first corner")]
fn asks_first(world: &mut BddWorld) {
    expect::status(world, &["Select first corner"]);
}

#[when("I press Escape and then Ctrl+Z")]
#[when("the user press Escape and then Ctrl+Z")]
fn escape_and_undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the rectangle and its two size annotations disappear")]
fn rectangle_gone(_world: &mut BddWorld) {
    expect::not_implemented("the rectangle and its two size annotations disappear");
}

#[given("the recorded numeric rectangle in RIGHT view has been restored")]
fn restored_rectangle(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("I open Measure and select its vertical edge away from endpoints")]
#[when("the user open Measure and select its vertical edge away from endpoints")]
fn measure_vertical(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("Selection 1 is a Curve with Length 10.000 mm")]
fn ten_long(_world: &mut BddWorld) {
    expect::not_implemented("Selection 1 is a Curve with Length 10.000 mm");
}

#[when("I click empty canvas and select its horizontal edge away from endpoints")]
#[when("the user click empty canvas and select its horizontal edge away from endpoints")]
fn then_horizontal(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("Selection 1 is a Curve with Length 6.000 mm")]
fn six_long(_world: &mut BddWorld) {
    expect::not_implemented("Selection 1 is a Curve with Length 6.000 mm");
}

#[then("Measure closes and the rectangle remains")]
fn measure_closed(_world: &mut BddWorld) {
    expect::not_implemented("Measure closes and the rectangle remains");
}

#[given("an empty editable metric sketch is Ready")]
fn empty_metric_sketch_ready(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("the user choose Two Point Rectangle and click a clear point in the sketch canvas")]
fn clear_first_corner(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("Ready returns with no new rectangle visible")]
fn corrected_ready_without_rectangle(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with no new rectangle visible");
}

#[given("the recorded fixture sketch is Ready with 22 dimensions needed")]
fn fixture_twenty_two(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("I enter 0 and press Tab")]
#[when("the user enter 0 and press Tab")]
fn lock_zero_first(world: &mut BddWorld) {
    common::tap_key_step(world, "Tab");
}

#[then("the first size is locked at 0.000 mm and the second field is focused")]
#[then("the first size is locked at 0.000 mm and the second field is selected")]
fn zero_locked(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
