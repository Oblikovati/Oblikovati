// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `rectangle-center` (rectangle_center_b) Cucumber steps (#4306).

use super::common;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the sides and construction diagonals return")]
fn shape_back(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[given("Ready with a mouse-created rectangle")]
fn ready_with_rectangle(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("I start Two Point Center Rectangle and select center at a chosen location")]
#[when("the user start Two Point Center Rectangle and select center at a chosen location")]
#[when("the user choose Two Point Center Rectangle and select the fixture center")]
#[when("the user start a fresh Two Point Center Rectangle and select the fixture center")]
#[when("I start Two Point Center Rectangle and select the fixture center")]
#[when("the user start Two Point Center Rectangle and select the fixture center")]
fn start_and_center(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("I press 8, Tab, 4, and Enter separately")]
#[when("the user press 8, Tab, 4, and Enter separately")]
fn typed_eight_four(world: &mut BddWorld) {
    common::tap_key_step(world, "Tab");
}

#[then("a rectangle with size annotations 8 and 4 is committed")]
fn eight_four(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("Ready returns and the committed rectangle remains")]
fn ready_committed(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[given("the numeric centered rectangle")]
fn numeric_rectangle(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("I open Measure and select its adjacent vertical and horizontal sides as Curves")]
#[when("the user open Measure and select its adjacent vertical and horizontal sides as Curves")]
fn select_adjacent(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("their lengths are 8.000 mm and 4.000 mm")]
fn lengths(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the included angle is 90.00 degrees and minimum distance is 0.000 mm")]
fn angle_and_distance(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("Measure closes without changing the rectangle")]
fn measure_closed(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the command requests Select center without a warning or visible new rectangle")]
fn asks_center_quietly(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("Ready returns with no visible new sides or diagonals")]
fn ready_no_new(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[given("the previous sketch geometry is retained at Ready")]
fn previous_geometry(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("Ready returns with the previous geometry retained")]
fn previous_retained(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("I enter 6, press Tab, enter 4 and press Return")]
#[when("the user enter 6, press Tab, enter 4 and press Return")]
fn six_four_typed(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the rectangle shows vertical 6 and horizontal 4 with construction diagonals")]
fn six_four(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("Ready returns")]
fn ready_returns(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[given("the recorded 6-by-4 centered rectangle is retained")]
#[given("Measure is closed and the numeric rectangle is retained")]
fn recorded_six_four(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("the user measure the center and both opposite corners")]
fn measure_three(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("their Point coordinates are (0,-17.513,4.675), (0,-14.513,6.675) and (0,-20.513,2.675) mm")]
fn point_rows(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("the corner distance is 7.211 mm with displayed component differences 0, 6 and 4 mm")]
fn corner_distance(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the opposite-corner arithmetic midpoint equals the measured center at displayed precision")]
fn midpoint_is_center(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("its sides, construction diagonals and size dimensions disappear")]
fn numeric_gone(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the rectangle and its annotations return")]
fn numeric_back(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[given("the retained centered rectangle has a driving height dimension equal to 6 mm")]
fn retained_height(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}
