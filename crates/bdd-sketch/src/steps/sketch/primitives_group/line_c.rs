// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line` (line_c) Cucumber steps (#4306).

use super::super::{dimensions_group::annotation, shared::undo};
use super::{common, line_draw, line_fixture};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("two connected segments have been accepted")]
#[given("Line is active with two accepted connected segments and a pending third preview")]
fn two_connected(world: &mut BddWorld) {
    line_draw::added(world, 2);
    line_draw::is_connected(world);
}

#[given("Line is active with its dynamic length field selected")]
fn length_field_selected(world: &mut BddWorld) {
    expect::text_shown(world, &["Select end of line", "Length"]);
}

#[then("both accepted segments remain visible and Line remains active")]
fn both_remain(world: &mut BddWorld) {
    line_draw::added(world, 2);
    line_draw::asks_for_next(world);
}

#[when("the user move the pointer to display a nonzero pending segment and press Ctrl+Z again")]
fn move_and_ctrl_z(world: &mut BddWorld) {
    line_draw::point_away(world);
    undo(world);
}

#[then("the accepted segments and pending preview remain visible")]
fn accepted_and_preview(world: &mut BddWorld) {
    line_draw::added(world, 2);
    line_draw::pending(world);
}

#[when("the user terminate Line through marking-menu OK and press Ctrl+Z at Ready")]
fn terminate_and_undo(world: &mut BddWorld) {
    line_draw::choose(world, "OK");
    line_draw::ended(world);
    undo(world);
}

#[then("the second accepted segment disappears")]
fn second_gone(world: &mut BddWorld) {
    line_draw::added(world, 1);
}

#[then("the second segment returns")]
fn second_back(world: &mut BddWorld) {
    line_draw::added(world, 2);
}

#[when("I press Ctrl+Y")]
#[when("the user press Ctrl+Y")]
fn ctrl_y(world: &mut BddWorld) {
    common::redo_step(world);
}

#[when("the user choose OK in the marking menu")]
fn ok_in_menu(world: &mut BddWorld) {
    line_draw::choose(world, "OK");
}

#[then("Line ends and Ready returns")]
fn line_ended(world: &mut BddWorld) {
    line_draw::ended(world);
}

#[then("the two accepted segments remain")]
fn two_remain(world: &mut BddWorld) {
    line_draw::added(world, 2);
    line_draw::is_connected(world);
}

#[then("the pending third preview is discarded")]
fn third_gone(world: &mut BddWorld) {
    line_draw::added(world, 2);
    line_draw::ended(world);
}

#[given("the separate one-segment chain is accepted and the next segment is pending")]
fn one_segment_pending(world: &mut BddWorld) {
    line_draw::added(world, 1);
    line_draw::pending(world);
}

#[when("I open the active menu")]
#[when("the user open the active menu")]
fn open_active_menu(world: &mut BddWorld) {
    line_draw::open_menu(world);
}

#[then("Restart is enabled and Close is disabled")]
fn restart_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Restart"], true);
    expect::widget_enabled(world, &["Close"], false);
}

#[when("I choose Restart")]
#[when("the user choose Restart")]
fn choose_restart(world: &mut BddWorld) {
    annotation::choose_row(world, "Restart");
}

#[then("the pending preview disappears and the accepted segment remains")]
fn preview_gone(world: &mut BddWorld) {
    line_draw::asks_for_start(world);
    line_draw::added(world, 1);
}

#[then("Line requests a new start point")]
fn new_start(world: &mut BddWorld) {
    line_draw::asks_for_start(world);
}

#[given(
    "two connected straight segments in the recorded triangle fixture have been accepted with Line still active"
)]
fn two_with_line_active(world: &mut BddWorld) {
    line_draw::chain(world, 2);
}

#[when("I open the active context menu and choose enabled Close")]
#[when("the user open the active context menu and choose enabled Close")]
fn choose_close(world: &mut BddWorld) {
    line_draw::choose(world, "Close");
}

#[then("a third edge connects the current end to the first point")]
fn third_edge(world: &mut BddWorld) {
    line_draw::is_triangle(world);
}

#[then("Line returns to start-point selection")]
fn back_to_start(world: &mut BddWorld) {
    line_draw::asks_for_start(world);
}

#[given("the recorded source line ends at (1550,190) with Line active")]
fn source_with_line_active(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user drag from (1550,190) to (1590,260) and release")]
fn drag_from_source(world: &mut BddWorld) {
    line_draw::drag(world, [0, 0], [40, 70]);
}

#[when("the user click (1590,300)")]
fn click_after_drag(world: &mut BddWorld) {
    line_draw::click_beside(world, [40, 110]);
}

#[then("a connected straight descending segment appears")]
fn connected_descending(world: &mut BddWorld) {
    line_draw::added(world, 1);
    line_fixture::descends(world);
}

#[when("the user drag from (1590,300) to (1530,350) and release")]
fn second_drag(world: &mut BddWorld) {
    line_draw::drag(world, [40, 110], [-20, 160]);
}
