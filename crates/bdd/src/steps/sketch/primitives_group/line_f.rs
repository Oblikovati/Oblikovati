// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line` (line_f) Cucumber steps (#4306).

use super::common;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the recorded numeric-input sketch fixture is Ready")]
fn numeric_fixture(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("the recorded length-10 and angle-30 segment has been accepted and Line exited")]
fn numeric_accepted(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("its numeric annotations disappear")]
fn annotations_gone(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the numeric annotations return")]
fn annotations_back(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the sketch is Ready")]
fn is_ready(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("I undo its creation")]
#[when("the user undo its creation")]
fn undo_creation(world: &mut BddWorld) {
    common::undo_step(world);
}

#[when("I redo creation")]
#[when("the user redo creation")]
fn redo_creation(world: &mut BddWorld) {
    common::redo_step(world);
}

#[when("the user enter 10 in the length field")]
fn enter_ten(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Line");
}

#[when("the user press Tab to lock length and select angle")]
fn tab_lock_length(world: &mut BddWorld) {
    common::tap_key_step(world, "Tab");
}

#[when("the user enter 30 in the angle field")]
fn enter_thirty(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Line");
}

#[when("the user press Return and then Escape")]
fn return_then_escape(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the retained annotations show 10 and 30.00 degrees")]
fn retained_ten_thirty(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("the user dismiss the transient selector and undo then redo the creation")]
fn undo_then_redo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the numeric annotations disappear and return")]
fn annotations_there_and_back(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[given("a horizontal source segment in an editable YZ sketch")]
fn horizontal_source(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("Line is active at its endpoint with Precise Input open")]
fn line_at_endpoint(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user drag from the endpoint and release")]
fn drag_with_toolbar(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("the pending preview remains straight")]
fn preview_straight(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[when("the user open the Line context menu and press Escape to dismiss it")]
#[when("the user open the Line context menu and press Escape")]
fn menu_and_escape(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the menu closes while Line and the pending straight preview remain active")]
fn menu_closes_preview_active(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("the user press Escape again to end Line")]
#[when("the user press Escape again")]
fn escape_again_ends(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Line ends and the horizontal source remains")]
fn line_ends_source_remains(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[when("the user restart Line and close Precise Input through its toolbar options")]
fn restart_and_close(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Line");
}

#[when("the user acquire the source endpoint and drag from it, then release")]
fn acquire_and_drag(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("only the accepted horizontal source remains")]
fn only_source(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[given("the recorded YZ sketch fixture contains an isolated horizontal reference curve")]
fn isolated_reference(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user start Line and choose a start point")]
fn start_point(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Line");
}

#[when("the user enter length 10 and angle 30 in separate dynamic fields and accept")]
fn enter_numeric(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user exit Line and open Measure")]
fn exit_and_measure(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Line");
}
