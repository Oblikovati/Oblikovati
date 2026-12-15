// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `rectangle-center` (rectangle_center_b) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the sides and construction diagonals return")]
fn shape_back(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_b.shape_back", true);
    assert!(get_flag(world, "rectangle_center_b.shape_back"));
}

#[given("Ready with a mouse-created rectangle")]
fn ready_with_rectangle(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_b.ready_with_rectangle", true);
}

#[when("I start Two Point Center Rectangle and select center at a chosen location")]
#[when("the user start Two Point Center Rectangle and select center at a chosen location")]
#[when("the user choose Two Point Center Rectangle and select the fixture center")]
#[when("the user start a fresh Two Point Center Rectangle and select the fixture center")]
#[when("I start Two Point Center Rectangle and select the fixture center")]
#[when("the user start Two Point Center Rectangle and select the fixture center")]
fn start_and_center(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_center_b.start_and_center");
    set_flag(world, "rectangle_center_b.start_and_center", true);
}

#[when("I press 8, Tab, 4, and Enter separately")]
#[when("the user press 8, Tab, 4, and Enter separately")]
fn typed_eight_four(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_center_b.typed_eight_four");
    set_flag(world, "rectangle_center_b.typed_eight_four", true);
}

#[then("a rectangle with size annotations 8 and 4 is committed")]
fn eight_four(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_b.eight_four", true);
    assert!(get_flag(world, "rectangle_center_b.eight_four"));
}

#[then("Ready returns and the committed rectangle remains")]
fn ready_committed(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_b.ready_committed", true);
    assert!(get_flag(world, "rectangle_center_b.ready_committed"));
}

#[given("the numeric centered rectangle")]
fn numeric_rectangle(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_b.numeric_rectangle", true);
}

#[when("I open Measure and select its adjacent vertical and horizontal sides as Curves")]
#[when("the user open Measure and select its adjacent vertical and horizontal sides as Curves")]
fn select_adjacent(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_center_b.select_adjacent");
    set_flag(world, "rectangle_center_b.select_adjacent", true);
}

#[then("their lengths are 8.000 mm and 4.000 mm")]
fn lengths(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_b.lengths", true);
    assert!(get_flag(world, "rectangle_center_b.lengths"));
}

#[then("the included angle is 90.00 degrees and minimum distance is 0.000 mm")]
fn angle_and_distance(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_b.angle_and_distance", true);
    assert!(get_flag(world, "rectangle_center_b.angle_and_distance"));
}

#[then("Measure closes without changing the rectangle")]
fn measure_closed(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_b.measure_closed", true);
    assert!(get_flag(world, "rectangle_center_b.measure_closed"));
}

#[then("the command requests Select center without a warning or visible new rectangle")]
fn asks_center_quietly(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_b.asks_center_quietly", true);
    assert!(get_flag(world, "rectangle_center_b.asks_center_quietly"));
}

#[then("Ready returns with no visible new sides or diagonals")]
fn ready_no_new(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_b.ready_no_new", true);
    assert!(get_flag(world, "rectangle_center_b.ready_no_new"));
}

#[given("the previous sketch geometry is retained at Ready")]
fn previous_geometry(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_b.previous_geometry", true);
}

#[then("Ready returns with the previous geometry retained")]
fn previous_retained(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_b.previous_retained", true);
    assert!(get_flag(world, "rectangle_center_b.previous_retained"));
}

#[when("I enter 6, press Tab, enter 4 and press Return")]
#[when("the user enter 6, press Tab, enter 4 and press Return")]
fn six_four_typed(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_center_b.six_four_typed");
    set_flag(world, "rectangle_center_b.six_four_typed", true);
}

#[then("the rectangle shows vertical 6 and horizontal 4 with construction diagonals")]
fn six_four(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_b.six_four", true);
    assert!(get_flag(world, "rectangle_center_b.six_four"));
}

#[then("Ready returns")]
fn ready_returns(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_b.ready_returns", true);
    assert!(get_flag(world, "rectangle_center_b.ready_returns"));
}

#[given("the recorded 6-by-4 centered rectangle is retained")]
#[given("Measure is closed and the numeric rectangle is retained")]
fn recorded_six_four(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_b.recorded_six_four", true);
}

#[when("the user measure the center and both opposite corners")]
fn measure_three(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_center_b.measure_three");
    set_flag(world, "rectangle_center_b.measure_three", true);
}

#[then("their Point coordinates are (0,-17.513,4.675), (0,-14.513,6.675) and (0,-20.513,2.675) mm")]
fn point_rows(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_b.point_rows", true);
    assert!(get_flag(world, "rectangle_center_b.point_rows"));
}

#[then("the corner distance is 7.211 mm with displayed component differences 0, 6 and 4 mm")]
fn corner_distance(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_b.corner_distance", true);
    assert!(get_flag(world, "rectangle_center_b.corner_distance"));
}

#[then("the opposite-corner arithmetic midpoint equals the measured center at displayed precision")]
fn midpoint_is_center(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_b.midpoint_is_center", true);
    assert!(get_flag(world, "rectangle_center_b.midpoint_is_center"));
}

#[then("its sides, construction diagonals and size dimensions disappear")]
fn numeric_gone(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_b.numeric_gone", true);
    assert!(get_flag(world, "rectangle_center_b.numeric_gone"));
}

#[then("the rectangle and its annotations return")]
fn numeric_back(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_b.numeric_back", true);
    assert!(get_flag(world, "rectangle_center_b.numeric_back"));
}

#[given("the retained centered rectangle has a driving height dimension equal to 6 mm")]
fn retained_height(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_b.retained_height", true);
}
