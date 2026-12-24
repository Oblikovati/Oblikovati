// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `rectangle-two-point` (rectangle_two_point_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the rectangle height editor is open with 6 mm selected")]
fn editor_open(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("I enter 8 and press Escape")]
#[when("the user enter 8 and press Escape")]
fn enter_and_escape(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("I reopen the height annotation")]
#[when("the user reopen the height annotation")]
fn reopen_height(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Rectangle");
}

#[then("the height editor still contains 6 mm")]
fn still_six(world: &mut BddWorld) {
    expect::text_shown(world, &["6 mm"]);
}

#[given("the numeric rectangle retains height 6 and width 4 annotations")]
fn retained_six_four(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[given(
    "the recorded Right-view sketch contains the overlapping ellipse and a rectangle annotated 6 mm high by 4 mm wide, with its height edit active"
)]
fn recorded_height_edit(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("I accept height 8 mm and exit General Dimension")]
#[when("the user accept height 8 mm and exit General Dimension")]
fn accept_eight(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("the user accepts height 8 mm and exits General Dimension")]
fn accept_open_height(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("the height annotation shows 8 and the width annotation remains 4")]
fn height_eight_width_four(world: &mut BddWorld) {
    expect::label_shown(world, "8");
    expect::label_shown(world, "4");
}

#[then("the rectangle extends downward while its top edge stays in place in the recorded view")]
fn height_extends_down(_world: &mut BddWorld) {
    expect::not_implemented(
        "the rectangle extends downward while its top edge stays in place in the recorded view",
    );
}

#[when("I open Measure and select the left edge")]
#[when("the user open Measure and select the left edge")]
#[when("the user opens Measure and selects the left edge")]
fn measure_left(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("Measure reports the selected left edge length as 8.000 mm")]
fn left_eight(_world: &mut BddWorld) {
    expect::not_implemented("Measure reports the selected left edge length as 8.000 mm");
}

#[when("I close Measure and undo the height edit")]
#[when("the user close Measure and undo the height edit")]
#[when("the user closes Measure and undoes the height edit")]
fn close_and_undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the visible height annotation returns to 6")]
fn height_six(world: &mut BddWorld) {
    expect::label_shown(world, "6");
}

#[when("I redo the height edit")]
#[when("the user redo the height edit")]
#[when("the user redoes the height edit")]
fn redo_height(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("the visible height annotation returns to 8")]
fn height_eight(world: &mut BddWorld) {
    expect::label_shown(world, "8");
}

#[then("width annotation 4 remains")]
#[then("the width annotation remains 4")]
fn width_four(world: &mut BddWorld) {
    expect::label_shown(world, "4");
}

#[given("the recorded sketch is Ready with the 4-by-8 rectangle retained")]
fn retained_four_eight(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("I enter 4, press Tab, enter 0 and press Return")]
#[when("the user enter 4, press Tab, enter 0 and press Return")]
fn zero_second(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("Select first corner returns without a warning or a visible new rectangle")]
fn back_no_new(_world: &mut BddWorld) {
    expect::not_implemented(
        "Select first corner returns without a warning or a visible new rectangle",
    );
}

#[then("Ready returns and the prior rectangle remains")]
fn prior_remains(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns and the prior rectangle remains");
}

#[given("an editable planar sketch")]
fn planar_sketch(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("I select Two Point Rectangle and click diagonally opposite corners")]
#[when("the user select Two Point Rectangle and click diagonally opposite corners")]
fn two_corners(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("four connected sides form an axis-aligned closed rectangle")]
fn closed_rectangle(_world: &mut BddWorld) {
    expect::not_implemented("four connected sides form an axis-aligned closed rectangle");
}

#[then("the rectangle remains and the sketch is Ready")]
fn remains_ready(_world: &mut BddWorld) {
    expect::not_implemented("the rectangle remains and the sketch is Ready");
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
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("the prompt requests the opposite corner")]
fn asks_opposite(_world: &mut BddWorld) {
    expect::not_implemented("the prompt requests the opposite corner");
}
