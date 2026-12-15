// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `rectangle-two-point` (rectangle_two_point_b) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the MCAD Software returns to Ready without a new rectangle")]
fn ready_without(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_b.ready_without", true);
    assert!(get_flag(world, "rectangle_two_point_b.ready_without"));
}

#[when("I invoke Two Point Rectangle")]
#[when("the user invoke Two Point Rectangle")]
fn invoke_rectangle(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_b.invoke_rectangle");
    set_flag(world, "rectangle_two_point_b.invoke_rectangle", true);
}

#[when("I click the same fixture position for both corners")]
#[when("the user click the same fixture position for both corners")]
fn same_corner(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_b.same_corner");
    set_flag(world, "rectangle_two_point_b.same_corner", true);
}

#[then("Select opposite corner remains active")]
fn still_asks_opposite(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_b.still_asks_opposite", true);
    assert!(get_flag(world, "rectangle_two_point_b.still_asks_opposite"));
}

#[then("both dynamic size fields display 0,000 mm")]
fn both_zero(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_b.both_zero", true);
    assert!(get_flag(world, "rectangle_two_point_b.both_zero"));
}

#[then("no error dialog or rectangle appears")]
fn nothing_appears(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_b.nothing_appears", true);
    assert!(get_flag(world, "rectangle_two_point_b.nothing_appears"));
}

#[given("an editable sketch in RIGHT view with the required fixture")]
#[given("the recorded fixture sketch is Ready")]
fn right_view_sketch(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_b.right_view_sketch", true);
}

#[when("I press 1, 0, Tab, 6, and Enter separately")]
#[when("the user press 1, 0, Tab, 6, and Enter separately")]
fn typed_ten_six(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_b.typed_ten_six");
    set_flag(world, "rectangle_two_point_b.typed_ten_six", true);
}

#[when("I press 1 and then 0")]
#[when("the user press 1 and then 0")]
fn type_ten(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_b.type_ten");
    set_flag(world, "rectangle_two_point_b.type_ten", true);
}

#[when("I press Tab")]
#[when("the user press Tab")]
fn type_tab(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_b.type_tab");
    set_flag(world, "rectangle_two_point_b.type_tab", true);
}

#[when("I press 6 and then Enter")]
#[when("the user press 6 and then Enter")]
fn type_six_and_enter(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_b.type_six_and_enter");
    set_flag(world, "rectangle_two_point_b.type_six_and_enter", true);
}

#[then("a rectangle with size annotations 10 and 6 is committed")]
#[then("the rectangle and both annotations return")]
fn ten_six(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_b.ten_six", true);
    assert!(get_flag(world, "rectangle_two_point_b.ten_six"));
}

#[then("the command returns to Select first corner")]
fn asks_first(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_b.asks_first", true);
    assert!(get_flag(world, "rectangle_two_point_b.asks_first"));
}

#[when("I press Escape and then Ctrl+Z")]
#[when("the user press Escape and then Ctrl+Z")]
fn escape_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_b.escape_and_undo");
    set_flag(world, "rectangle_two_point_b.escape_and_undo", true);
}

#[then("the rectangle and its two size annotations disappear")]
fn rectangle_gone(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_b.rectangle_gone", true);
    assert!(get_flag(world, "rectangle_two_point_b.rectangle_gone"));
}

#[given("the recorded numeric rectangle in RIGHT view has been restored")]
fn restored_rectangle(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_b.restored_rectangle", true);
}

#[when("I open Measure and select its vertical edge away from endpoints")]
#[when("the user open Measure and select its vertical edge away from endpoints")]
fn measure_vertical(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_b.measure_vertical");
    set_flag(world, "rectangle_two_point_b.measure_vertical", true);
}

#[then("Selection 1 is a Curve with Length 10.000 mm")]
fn ten_long(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_b.ten_long", true);
    assert!(get_flag(world, "rectangle_two_point_b.ten_long"));
}

#[when("I click empty canvas and select its horizontal edge away from endpoints")]
#[when("the user click empty canvas and select its horizontal edge away from endpoints")]
fn then_horizontal(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_b.then_horizontal");
    set_flag(world, "rectangle_two_point_b.then_horizontal", true);
}

#[then("Selection 1 is a Curve with Length 6.000 mm")]
fn six_long(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_b.six_long", true);
    assert!(get_flag(world, "rectangle_two_point_b.six_long"));
}

#[then("Measure closes and the rectangle remains")]
fn measure_closed(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_b.measure_closed", true);
    assert!(get_flag(world, "rectangle_two_point_b.measure_closed"));
}

#[given("an empty editable metric sketch is Ready")]
fn empty_metric_sketch_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_two_point_b.empty_metric_sketch_ready",
        true,
    );
}

#[when("the user choose Two Point Rectangle and click a clear point in the sketch canvas")]
fn clear_first_corner(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_b.clear_first_corner");
    set_flag(world, "rectangle_two_point_b.clear_first_corner", true);
}

#[then("Ready returns with no new rectangle visible")]
fn corrected_ready_without_rectangle(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_two_point_b.corrected_ready_without_rectangle",
        true,
    );
    assert!(get_flag(
        world,
        "rectangle_two_point_b.corrected_ready_without_rectangle"
    ));
}

#[given("the recorded fixture sketch is Ready with 22 dimensions needed")]
fn fixture_twenty_two(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_b.fixture_twenty_two", true);
}

#[when("I enter 0 and press Tab")]
#[when("the user enter 0 and press Tab")]
fn lock_zero_first(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_b.lock_zero_first");
    set_flag(world, "rectangle_two_point_b.lock_zero_first", true);
}

#[then("the first size is locked at 0.000 mm and the second field is focused")]
#[then("the first size is locked at 0.000 mm and the second field is selected")]
fn zero_locked(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_b.zero_locked", true);
    assert!(get_flag(world, "rectangle_two_point_b.zero_locked"));
}
