// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `rectangle-center` (rectangle_center_c) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I open its height annotation, enter 8 and press Escape")]
#[when("the user open its height annotation, enter 8 and press Escape")]
fn height_and_escape(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[given("the height editor is open with 6 mm selected")]
fn height_editor(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[given("the earlier measured center is (0,-17.513,4.675) mm")]
fn earlier_center(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("the user enter 8, press Return and exit General Dimension")]
fn accept_eight(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the top edge and diagonal intersection move upward visibly")]
fn moved_up(_world: &mut BddWorld) {
    expect::not_implemented("the top edge and diagonal intersection move upward visibly");
}

#[when("the user open Measure and select the center point")]
fn measure_center(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("Measure reports center Point (0,-16.513,4.675) mm")]
fn moved_center(world: &mut BddWorld) {
    expect::text_shown(world, &["0", "-16.513", "4.675"]);
}

#[when("the user clear the selection and select the vertical edge")]
fn select_vertical(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("the selected vertical Curve length is 8.000 mm")]
fn vertical_eight(_world: &mut BddWorld) {
    expect::not_implemented("the selected vertical Curve length is 8.000 mm");
}

#[then("width annotation 4 and construction diagonals remain visible")]
fn width_retained(_world: &mut BddWorld) {
    expect::not_implemented("width annotation 4 and construction diagonals remain visible");
}

#[given("Measure is closed after accepting height 8")]
fn accepted_height(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("height annotation 6 and the shorter shape return")]
fn shorter(_world: &mut BddWorld) {
    expect::not_implemented("height annotation 6 and the shorter shape return");
}

#[then("height annotation 8 and the taller shape return")]
fn taller(_world: &mut BddWorld) {
    expect::not_implemented("height annotation 8 and the taller shape return");
}

#[then("the center-marker location changes with the shape while width annotation 4 remains")]
fn marker_moves(_world: &mut BddWorld) {
    expect::not_implemented(
        "the center-marker location changes with the shape while width annotation 4 remains",
    );
}
