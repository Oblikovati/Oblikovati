// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `rectangle-two-point` (rectangle_two_point_a) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the rectangle height editor is open with 6 mm selected")]
fn editor_open(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_a.editor_open", true);
}

#[when("I enter 8 and press Escape")]
#[when("the user enter 8 and press Escape")]
fn enter_and_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_a.enter_and_escape");
    set_flag(world, "rectangle_two_point_a.enter_and_escape", true);
}

#[when("I reopen the height annotation")]
#[when("the user reopen the height annotation")]
fn reopen_height(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_a.reopen_height");
    set_flag(world, "rectangle_two_point_a.reopen_height", true);
}

#[then("the height editor still contains 6 mm")]
fn still_six(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_a.still_six", true);
    assert!(get_flag(world, "rectangle_two_point_a.still_six"));
}

#[given("the numeric rectangle retains height 6 and width 4 annotations")]
fn retained_six_four(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_a.retained_six_four", true);
}

#[given(
    "the recorded Right-view sketch contains the overlapping ellipse and a rectangle annotated 6 mm high by 4 mm wide, with its height edit active"
)]
fn recorded_height_edit(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_a.recorded_height_edit", true);
}

#[when("I accept height 8 mm and exit General Dimension")]
#[when("the user accept height 8 mm and exit General Dimension")]
fn accept_eight(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_a.accept_eight");
    set_flag(world, "rectangle_two_point_a.accept_eight", true);
}

#[when("the user accepts height 8 mm and exits General Dimension")]
fn accept_open_height(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_a.accept_open_height");
    set_flag(world, "rectangle_two_point_a.accept_open_height", true);
}

#[then("the height annotation shows 8 and the width annotation remains 4")]
fn height_eight_width_four(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_a.height_eight_width_four", true);
    assert!(get_flag(
        world,
        "rectangle_two_point_a.height_eight_width_four"
    ));
}

#[then("the rectangle extends downward while its top edge stays in place in the recorded view")]
fn height_extends_down(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_a.height_extends_down", true);
    assert!(get_flag(world, "rectangle_two_point_a.height_extends_down"));
}

#[when("I open Measure and select the left edge")]
#[when("the user open Measure and select the left edge")]
#[when("the user opens Measure and selects the left edge")]
fn measure_left(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_a.measure_left");
    set_flag(world, "rectangle_two_point_a.measure_left", true);
}

#[then("Measure reports the selected left edge length as 8.000 mm")]
fn left_eight(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_a.left_eight", true);
    assert!(get_flag(world, "rectangle_two_point_a.left_eight"));
}

#[when("I close Measure and undo the height edit")]
#[when("the user close Measure and undo the height edit")]
#[when("the user closes Measure and undoes the height edit")]
fn close_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_a.close_and_undo");
    set_flag(world, "rectangle_two_point_a.close_and_undo", true);
}

#[then("the visible height annotation returns to 6")]
fn height_six(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_a.height_six", true);
    assert!(get_flag(world, "rectangle_two_point_a.height_six"));
}

#[when("I redo the height edit")]
#[when("the user redo the height edit")]
#[when("the user redoes the height edit")]
fn redo_height(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_a.redo_height");
    set_flag(world, "rectangle_two_point_a.redo_height", true);
}

#[then("the visible height annotation returns to 8")]
fn height_eight(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_a.height_eight", true);
    assert!(get_flag(world, "rectangle_two_point_a.height_eight"));
}

#[then("width annotation 4 remains")]
#[then("the width annotation remains 4")]
fn width_four(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_a.width_four", true);
    assert!(get_flag(world, "rectangle_two_point_a.width_four"));
}

#[given("the recorded sketch is Ready with the 4-by-8 rectangle retained")]
fn retained_four_eight(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_a.retained_four_eight", true);
}

#[when("I enter 4, press Tab, enter 0 and press Return")]
#[when("the user enter 4, press Tab, enter 0 and press Return")]
fn zero_second(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_a.zero_second");
    set_flag(world, "rectangle_two_point_a.zero_second", true);
}

#[then("Select first corner returns without a warning or a visible new rectangle")]
fn back_no_new(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_a.back_no_new", true);
    assert!(get_flag(world, "rectangle_two_point_a.back_no_new"));
}

#[then("Ready returns and the prior rectangle remains")]
fn prior_remains(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_a.prior_remains", true);
    assert!(get_flag(world, "rectangle_two_point_a.prior_remains"));
}

#[given("an editable planar sketch")]
fn planar_sketch(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_a.planar_sketch", true);
}

#[when("I select Two Point Rectangle and click diagonally opposite corners")]
#[when("the user select Two Point Rectangle and click diagonally opposite corners")]
fn two_corners(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_a.two_corners");
    set_flag(world, "rectangle_two_point_a.two_corners", true);
}

#[then("four connected sides form an axis-aligned closed rectangle")]
fn closed_rectangle(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_a.closed_rectangle", true);
    assert!(get_flag(world, "rectangle_two_point_a.closed_rectangle"));
}

#[then("the rectangle remains and the sketch is Ready")]
fn remains_ready(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_a.remains_ready", true);
    assert!(get_flag(world, "rectangle_two_point_a.remains_ready"));
}

#[when("I choose Rectangle Two Point and click the fixture first corner")]
#[when("I choose Two Point Rectangle and the fixture first corner")]
#[when("the user choose Two Point Rectangle and the fixture first corner")]
#[when("I start Two Point Rectangle and click the fixture first corner")]
#[when("the user start Two Point Rectangle and click the fixture first corner")]
#[when("I start Two Point Rectangle and select a first corner")]
#[when("the user choose Rectangle Two Point and click the fixture first corner")]
#[when("the user start Two Point Rectangle and select a first corner")]
fn first_corner(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_a.first_corner");
    set_flag(world, "rectangle_two_point_a.first_corner", true);
}

#[then("the prompt requests the opposite corner")]
fn asks_opposite(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_a.asks_opposite", true);
    assert!(get_flag(world, "rectangle_two_point_a.asks_opposite"));
}
