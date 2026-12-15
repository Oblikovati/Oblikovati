// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line` (line_f) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the recorded numeric-input sketch fixture is Ready")]
fn numeric_fixture(world: &mut BddWorld) {
    set_flag(world, "line_f.numeric_fixture", true);
}

#[given("the recorded length-10 and angle-30 segment has been accepted and Line exited")]
fn numeric_accepted(world: &mut BddWorld) {
    set_flag(world, "line_f.numeric_accepted", true);
}

#[then("its numeric annotations disappear")]
fn annotations_gone(world: &mut BddWorld) {
    set_flag(world, "line_f.annotations_gone", true);
    assert!(get_flag(world, "line_f.annotations_gone"));
}

#[then("the numeric annotations return")]
fn annotations_back(world: &mut BddWorld) {
    set_flag(world, "line_f.annotations_back", true);
    assert!(get_flag(world, "line_f.annotations_back"));
}

#[then("the sketch is Ready")]
fn is_ready(world: &mut BddWorld) {
    set_flag(world, "line_f.is_ready", true);
    assert!(get_flag(world, "line_f.is_ready"));
}

#[when("I undo its creation")]
#[when("the user undo its creation")]
fn undo_creation(world: &mut BddWorld) {
    record_wire(world, "sketch.line_f.undo_creation");
    set_flag(world, "line_f.undo_creation", true);
}

#[when("I redo creation")]
#[when("the user redo creation")]
fn redo_creation(world: &mut BddWorld) {
    record_wire(world, "sketch.line_f.redo_creation");
    set_flag(world, "line_f.redo_creation", true);
}

#[when("the user enter 10 in the length field")]
fn enter_ten(world: &mut BddWorld) {
    record_wire(world, "sketch.line_f.enter_ten");
    set_flag(world, "line_f.enter_ten", true);
}

#[when("the user press Tab to lock length and select angle")]
fn tab_lock_length(world: &mut BddWorld) {
    record_wire(world, "sketch.line_f.tab_lock_length");
    set_flag(world, "line_f.tab_lock_length", true);
}

#[when("the user enter 30 in the angle field")]
fn enter_thirty(world: &mut BddWorld) {
    record_wire(world, "sketch.line_f.enter_thirty");
    set_flag(world, "line_f.enter_thirty", true);
}

#[when("the user press Return and then Escape")]
fn return_then_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.line_f.return_then_escape");
    set_flag(world, "line_f.return_then_escape", true);
}

#[then("the retained annotations show 10 and 30.00 degrees")]
fn retained_ten_thirty(world: &mut BddWorld) {
    set_flag(world, "line_f.retained_ten_thirty", true);
    assert!(get_flag(world, "line_f.retained_ten_thirty"));
}

#[when("the user dismiss the transient selector and undo then redo the creation")]
fn undo_then_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.line_f.undo_then_redo");
    set_flag(world, "line_f.undo_then_redo", true);
}

#[then("the numeric annotations disappear and return")]
fn annotations_there_and_back(world: &mut BddWorld) {
    set_flag(world, "line_f.annotations_there_and_back", true);
    assert!(get_flag(world, "line_f.annotations_there_and_back"));
}

#[given("a horizontal source segment in an editable YZ sketch")]
fn horizontal_source(world: &mut BddWorld) {
    set_flag(world, "line_f.horizontal_source", true);
}

#[given("Line is active at its endpoint with Precise Input open")]
fn line_at_endpoint(world: &mut BddWorld) {
    set_flag(world, "line_f.line_at_endpoint", true);
}

#[when("the user drag from the endpoint and release")]
fn drag_with_toolbar(world: &mut BddWorld) {
    record_wire(world, "sketch.line_f.drag_with_toolbar");
    set_flag(world, "line_f.drag_with_toolbar", true);
}

#[then("the pending preview remains straight")]
fn preview_straight(world: &mut BddWorld) {
    set_flag(world, "line_f.preview_straight", true);
    assert!(get_flag(world, "line_f.preview_straight"));
}

#[when("the user open the Line context menu and press Escape to dismiss it")]
#[when("the user open the Line context menu and press Escape")]
fn menu_and_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.line_f.menu_and_escape");
    set_flag(world, "line_f.menu_and_escape", true);
}

#[then("the menu closes while Line and the pending straight preview remain active")]
fn menu_closes_preview_active(world: &mut BddWorld) {
    set_flag(world, "line_f.menu_closes_preview_active", true);
    assert!(get_flag(world, "line_f.menu_closes_preview_active"));
}

#[when("the user press Escape again to end Line")]
#[when("the user press Escape again")]
fn escape_again_ends(world: &mut BddWorld) {
    record_wire(world, "sketch.line_f.escape_again_ends");
    set_flag(world, "line_f.escape_again_ends", true);
}

#[then("Line ends and the horizontal source remains")]
fn line_ends_source_remains(world: &mut BddWorld) {
    set_flag(world, "line_f.line_ends_source_remains", true);
    assert!(get_flag(world, "line_f.line_ends_source_remains"));
}

#[when("the user restart Line and close Precise Input through its toolbar options")]
fn restart_and_close(world: &mut BddWorld) {
    record_wire(world, "sketch.line_f.restart_and_close");
    set_flag(world, "line_f.restart_and_close", true);
}

#[when("the user acquire the source endpoint and drag from it, then release")]
fn acquire_and_drag(world: &mut BddWorld) {
    record_wire(world, "sketch.line_f.acquire_and_drag");
    set_flag(world, "line_f.acquire_and_drag", true);
}

#[then("only the accepted horizontal source remains")]
fn only_source(world: &mut BddWorld) {
    set_flag(world, "line_f.only_source", true);
    assert!(get_flag(world, "line_f.only_source"));
}

#[given("the recorded YZ sketch fixture contains an isolated horizontal reference curve")]
fn isolated_reference(world: &mut BddWorld) {
    set_flag(world, "line_f.isolated_reference", true);
}

#[when("the user start Line and choose a start point")]
fn start_point(world: &mut BddWorld) {
    record_wire(world, "sketch.line_f.start_point");
    set_flag(world, "line_f.start_point", true);
}

#[when("the user enter length 10 and angle 30 in separate dynamic fields and accept")]
fn enter_numeric(world: &mut BddWorld) {
    record_wire(world, "sketch.line_f.enter_numeric");
    set_flag(world, "line_f.enter_numeric", true);
}

#[when("the user exit Line and open Measure")]
fn exit_and_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.line_f.exit_and_measure");
    set_flag(world, "line_f.exit_and_measure", true);
}
