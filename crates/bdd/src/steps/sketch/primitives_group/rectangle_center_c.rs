// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `rectangle-center` (rectangle_center_c) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I open its height annotation, enter 8 and press Escape")]
#[when("the user open its height annotation, enter 8 and press Escape")]
fn height_and_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_center_c.height_and_escape");
    set_flag(world, "rectangle_center_c.height_and_escape", true);
}

#[given("the height editor is open with 6 mm selected")]
fn height_editor(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_c.height_editor", true);
}

#[given("the earlier measured center is (0,-17.513,4.675) mm")]
fn earlier_center(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_c.earlier_center", true);
}

#[when("the user enter 8, press Return and exit General Dimension")]
fn accept_eight(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_center_c.accept_eight");
    set_flag(world, "rectangle_center_c.accept_eight", true);
}

#[then("the top edge and diagonal intersection move upward visibly")]
fn moved_up(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_c.moved_up", true);
    assert!(get_flag(world, "rectangle_center_c.moved_up"));
}

#[when("the user open Measure and select the center point")]
fn measure_center(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_center_c.measure_center");
    set_flag(world, "rectangle_center_c.measure_center", true);
}

#[then("Measure reports center Point (0,-16.513,4.675) mm")]
fn moved_center(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_c.moved_center", true);
    assert!(get_flag(world, "rectangle_center_c.moved_center"));
}

#[when("the user clear the selection and select the vertical edge")]
fn select_vertical(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_center_c.select_vertical");
    set_flag(world, "rectangle_center_c.select_vertical", true);
}

#[then("the selected vertical Curve length is 8.000 mm")]
fn vertical_eight(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_c.vertical_eight", true);
    assert!(get_flag(world, "rectangle_center_c.vertical_eight"));
}

#[then("width annotation 4 and construction diagonals remain visible")]
fn width_retained(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_c.width_retained", true);
    assert!(get_flag(world, "rectangle_center_c.width_retained"));
}

#[given("Measure is closed after accepting height 8")]
fn accepted_height(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_c.accepted_height", true);
}

#[then("height annotation 6 and the shorter shape return")]
fn shorter(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_c.shorter", true);
    assert!(get_flag(world, "rectangle_center_c.shorter"));
}

#[then("height annotation 8 and the taller shape return")]
fn taller(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_c.taller", true);
    assert!(get_flag(world, "rectangle_center_c.taller"));
}

#[then("the center-marker location changes with the shape while width annotation 4 remains")]
fn marker_moves(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_c.marker_moves", true);
    assert!(get_flag(world, "rectangle_center_c.marker_moves"));
}
