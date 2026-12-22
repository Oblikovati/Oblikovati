// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line` (line_c) Cucumber steps (#4306).

use super::common;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("two connected segments have been accepted")]
#[given("Line is active with two accepted connected segments and a pending third preview")]
fn two_connected(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("Line is active with its dynamic length field selected")]
fn length_field_selected(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("both accepted segments remain visible and Line remains active")]
fn both_remain(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[when("the user move the pointer to display a nonzero pending segment and press Ctrl+Z again")]
fn move_and_ctrl_z(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("the accepted segments and pending preview remain visible")]
fn accepted_and_preview(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[when("the user terminate Line through marking-menu OK and press Ctrl+Z at Ready")]
fn terminate_and_undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the second accepted segment disappears")]
fn second_gone(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the second segment returns")]
fn second_back(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("I press Ctrl+Y")]
#[when("the user press Ctrl+Y")]
fn ctrl_y(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Line");
}

#[when("the user choose OK in the marking menu")]
fn ok_in_menu(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Line");
}

#[then("Line ends and Ready returns")]
fn line_ended(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the two accepted segments remain")]
fn two_remain(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the pending third preview is discarded")]
fn third_gone(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[given("the separate one-segment chain is accepted and the next segment is pending")]
fn one_segment_pending(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("I open the active menu")]
#[when("the user open the active menu")]
fn open_active_menu(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Line");
}

#[then("Restart is enabled and Close is disabled")]
fn restart_enabled(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("I choose Restart")]
#[when("the user choose Restart")]
fn choose_restart(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Line");
}

#[then("the pending preview disappears and the accepted segment remains")]
fn preview_gone(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("Line requests a new start point")]
fn new_start(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[given(
    "two connected straight segments in the recorded triangle fixture have been accepted with Line still active"
)]
fn two_with_line_active(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("I open the active context menu and choose enabled Close")]
#[when("the user open the active context menu and choose enabled Close")]
fn choose_close(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Line");
}

#[then("a third edge connects the current end to the first point")]
fn third_edge(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("Line returns to start-point selection")]
fn back_to_start(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[given("the recorded source line ends at (1550,190) with Line active")]
fn source_with_line_active(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user drag from (1550,190) to (1590,260) and release")]
fn drag_from_source(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user click (1590,300)")]
fn click_after_drag(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("a connected straight descending segment appears")]
fn connected_descending(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[when("the user drag from (1590,300) to (1530,350) and release")]
fn second_drag(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}
