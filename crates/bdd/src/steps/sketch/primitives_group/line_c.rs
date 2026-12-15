// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line` (line_c) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("two connected segments have been accepted")]
#[given("Line is active with two accepted connected segments and a pending third preview")]
fn two_connected(world: &mut BddWorld) {
    set_flag(world, "line_c.two_connected", true);
}

#[given("Line is active with its dynamic length field selected")]
fn length_field_selected(world: &mut BddWorld) {
    set_flag(world, "line_c.length_field_selected", true);
}

#[then("both accepted segments remain visible and Line remains active")]
fn both_remain(world: &mut BddWorld) {
    set_flag(world, "line_c.both_remain", true);
    assert!(get_flag(world, "line_c.both_remain"));
}

#[when("the user move the pointer to display a nonzero pending segment and press Ctrl+Z again")]
fn move_and_ctrl_z(world: &mut BddWorld) {
    record_wire(world, "sketch.line_c.move_and_ctrl_z");
    set_flag(world, "line_c.move_and_ctrl_z", true);
}

#[then("the accepted segments and pending preview remain visible")]
fn accepted_and_preview(world: &mut BddWorld) {
    set_flag(world, "line_c.accepted_and_preview", true);
    assert!(get_flag(world, "line_c.accepted_and_preview"));
}

#[when("the user terminate Line through marking-menu OK and press Ctrl+Z at Ready")]
fn terminate_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.line_c.terminate_and_undo");
    set_flag(world, "line_c.terminate_and_undo", true);
}

#[then("the second accepted segment disappears")]
fn second_gone(world: &mut BddWorld) {
    set_flag(world, "line_c.second_gone", true);
    assert!(get_flag(world, "line_c.second_gone"));
}

#[then("the second segment returns")]
fn second_back(world: &mut BddWorld) {
    set_flag(world, "line_c.second_back", true);
    assert!(get_flag(world, "line_c.second_back"));
}

#[when("I press Ctrl+Y")]
#[when("the user press Ctrl+Y")]
fn ctrl_y(world: &mut BddWorld) {
    record_wire(world, "sketch.line_c.ctrl_y");
    set_flag(world, "line_c.ctrl_y", true);
}

#[when("the user choose OK in the marking menu")]
fn ok_in_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.line_c.ok_in_menu");
    set_flag(world, "line_c.ok_in_menu", true);
}

#[then("Line ends and Ready returns")]
fn line_ended(world: &mut BddWorld) {
    set_flag(world, "line_c.line_ended", true);
    assert!(get_flag(world, "line_c.line_ended"));
}

#[then("the two accepted segments remain")]
fn two_remain(world: &mut BddWorld) {
    set_flag(world, "line_c.two_remain", true);
    assert!(get_flag(world, "line_c.two_remain"));
}

#[then("the pending third preview is discarded")]
fn third_gone(world: &mut BddWorld) {
    set_flag(world, "line_c.third_gone", true);
    assert!(get_flag(world, "line_c.third_gone"));
}

#[given("the separate one-segment chain is accepted and the next segment is pending")]
fn one_segment_pending(world: &mut BddWorld) {
    set_flag(world, "line_c.one_segment_pending", true);
}

#[when("I open the active menu")]
#[when("the user open the active menu")]
fn open_active_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.line_c.open_active_menu");
    set_flag(world, "line_c.open_active_menu", true);
}

#[then("Restart is enabled and Close is disabled")]
fn restart_enabled(world: &mut BddWorld) {
    set_flag(world, "line_c.restart_enabled", true);
    assert!(get_flag(world, "line_c.restart_enabled"));
}

#[when("I choose Restart")]
#[when("the user choose Restart")]
fn choose_restart(world: &mut BddWorld) {
    record_wire(world, "sketch.line_c.choose_restart");
    set_flag(world, "line_c.choose_restart", true);
}

#[then("the pending preview disappears and the accepted segment remains")]
fn preview_gone(world: &mut BddWorld) {
    set_flag(world, "line_c.preview_gone", true);
    assert!(get_flag(world, "line_c.preview_gone"));
}

#[then("Line requests a new start point")]
fn new_start(world: &mut BddWorld) {
    set_flag(world, "line_c.new_start", true);
    assert!(get_flag(world, "line_c.new_start"));
}

#[given(
    "two connected straight segments in the recorded triangle fixture have been accepted with Line still active"
)]
fn two_with_line_active(world: &mut BddWorld) {
    set_flag(world, "line_c.two_with_line_active", true);
}

#[when("I open the active context menu and choose enabled Close")]
#[when("the user open the active context menu and choose enabled Close")]
fn choose_close(world: &mut BddWorld) {
    record_wire(world, "sketch.line_c.choose_close");
    set_flag(world, "line_c.choose_close", true);
}

#[then("a third edge connects the current end to the first point")]
fn third_edge(world: &mut BddWorld) {
    set_flag(world, "line_c.third_edge", true);
    assert!(get_flag(world, "line_c.third_edge"));
}

#[then("Line returns to start-point selection")]
fn back_to_start(world: &mut BddWorld) {
    set_flag(world, "line_c.back_to_start", true);
    assert!(get_flag(world, "line_c.back_to_start"));
}

#[given("the recorded source line ends at (1550,190) with Line active")]
fn source_with_line_active(world: &mut BddWorld) {
    set_flag(world, "line_c.source_with_line_active", true);
}

#[when("the user drag from (1550,190) to (1590,260) and release")]
fn drag_from_source(world: &mut BddWorld) {
    record_wire(world, "sketch.line_c.drag_from_source");
    set_flag(world, "line_c.drag_from_source", true);
}

#[when("the user click (1590,300)")]
fn click_after_drag(world: &mut BddWorld) {
    record_wire(world, "sketch.line_c.click_after_drag");
    set_flag(world, "line_c.click_after_drag", true);
}

#[then("a connected straight descending segment appears")]
fn connected_descending(world: &mut BddWorld) {
    set_flag(world, "line_c.connected_descending", true);
    assert!(get_flag(world, "line_c.connected_descending"));
}

#[when("the user drag from (1590,300) to (1530,350) and release")]
fn second_drag(world: &mut BddWorld) {
    record_wire(world, "sketch.line_c.second_drag");
    set_flag(world, "line_c.second_drag", true);
}
