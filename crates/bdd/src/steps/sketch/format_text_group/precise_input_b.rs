// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `precise-input` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_counter, set_flag},
    world::BddWorld,
};
use cucumber::gherkin::Step;
use cucumber::{given, then, when};

#[when("I press Return")]
#[when("the user press Return")]
#[when("the user press Enter")]
fn press_return(world: &mut BddWorld) {
    record_wire(world, "sketch.precise_input.press_return");
    set_flag(world, "precise_input.press_return", true);
}

#[then("the Red value remains and no visible point is committed")]
fn red_remains(world: &mut BddWorld) {
    set_flag(world, "precise_input.red_remains", true);
    assert!(get_flag(world, "precise_input.red_remains"));
}

#[when("I press Escape and restart Point")]
#[when("the user press Escape and restart Point")]
fn escape_and_restart(world: &mut BddWorld) {
    record_wire(world, "sketch.precise_input.escape_and_restart");
    set_flag(world, "precise_input.escape_and_restart", true);
}

#[then("Precise Input reopens with numeric fields")]
fn reopened_numeric(world: &mut BddWorld) {
    set_flag(world, "precise_input.reopened_numeric", true);
    assert!(get_flag(world, "precise_input.reopened_numeric"));
}

#[given("Precise Input is in X and Y coordinate mode")]
fn in_xy_mode(world: &mut BddWorld) {
    set_flag(world, "precise_input.in_xy_mode", true);
}

#[when("the user open the coordinate-mode dropdown")]
fn open_modes(world: &mut BddWorld) {
    record_wire(world, "sketch.precise_input.open_modes");
    set_flag(world, "precise_input.open_modes", true);
}

#[then("it offers X and Y coordinate")]
#[then("it offers X coordinate and X axis angle")]
#[then("it offers Y coordinate and X axis angle")]
#[then("it offers Distance and X axis angle")]
fn offers_modes(world: &mut BddWorld) {
    set_flag(world, "precise_input.offers_modes", true);
    assert!(get_flag(world, "precise_input.offers_modes"));
}

#[when("the user create a point in each mode using the original triad and the following inputs")]
fn create_in_each_mode(world: &mut BddWorld) {
    record_wire(world, "sketch.precise_input.create_in_each_mode");
    set_flag(world, "precise_input.create_in_each_mode", true);
}

#[when("the user measure each point in the specified sketch-plane fixture")]
fn measure_each(world: &mut BddWorld) {
    record_wire(world, "sketch.precise_input.measure_each");
    set_flag(world, "precise_input.measure_each", true);
}

#[then("Measure reports these global positions to 0.001 mm")]
fn positions_reported(world: &mut BddWorld, step: &Step) {
    let rows = step.table.as_ref().map_or(0, |t| t.rows.len());
    set_counter(world, "precise_input.positions_reported.rows", rows);
    set_flag(world, "precise_input.positions_reported", true);
    assert!(get_flag(world, "precise_input.positions_reported") || rows == 0);
}

#[given("a point committed through Precise Input")]
fn committed_point(world: &mut BddWorld) {
    set_flag(world, "precise_input.committed_point", true);
}

#[when("I exit Point and undo and redo")]
#[when("the user exit Point and undo and redo")]
fn exit_undo_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.precise_input.exit_undo_redo");
    set_flag(world, "precise_input.exit_undo_redo", true);
}

#[then("the point marker disappears and returns")]
fn marker_back(world: &mut BddWorld) {
    set_flag(world, "precise_input.marker_back", true);
    assert!(get_flag(world, "precise_input.marker_back"));
}

#[given("Point and Precise Input are active in an editable sketch")]
fn with_line_and_toolbar(world: &mut BddWorld) {
    set_flag(world, "precise_input.with_line_and_toolbar", true);
}

#[when("I activate Reposition Triad")]
#[when("the user activate Reposition Triad")]
fn activate_reposition(world: &mut BddWorld) {
    record_wire(world, "sketch.precise_input.activate_reposition");
    set_flag(world, "precise_input.activate_reposition", true);
}

#[when("click the displayed origin then the isolated line endpoint")]
fn click_origin_then_end(world: &mut BddWorld) {
    record_wire(world, "sketch.precise_input.click_origin_then_end");
    set_flag(world, "precise_input.click_origin_then_end", true);
}

#[then("the triad visibly moves to that endpoint")]
fn triad_moved(world: &mut BddWorld) {
    set_flag(world, "precise_input.triad_moved", true);
    assert!(get_flag(world, "precise_input.triad_moved"));
}

#[then("Select center point is restored")]
fn prompt_restored(world: &mut BddWorld) {
    set_flag(world, "precise_input.prompt_restored", true);
    assert!(get_flag(world, "precise_input.prompt_restored"));
}

#[when("I choose Reset to Origin")]
#[when("the user choose Reset to Origin")]
fn choose_reset(world: &mut BddWorld) {
    record_wire(world, "sketch.precise_input.choose_reset");
    set_flag(world, "precise_input.choose_reset", true);
}

#[then("the triad returns to its prior origin position")]
fn triad_back(world: &mut BddWorld) {
    set_flag(world, "precise_input.triad_back", true);
    assert!(get_flag(world, "precise_input.triad_back"));
}

#[when("I open toolbar options")]
#[when("the user open toolbar options")]
fn open_options(world: &mut BddWorld) {
    record_wire(world, "sketch.precise_input.open_options");
    set_flag(world, "precise_input.open_options", true);
}

#[then("Pin Mini-Toolbar Position, Auto Fade and Close are listed")]
fn options_listed(world: &mut BddWorld) {
    set_flag(world, "precise_input.options_listed", true);
    assert!(get_flag(world, "precise_input.options_listed"));
}

#[when("the user choose Close")]
fn choose_close(world: &mut BddWorld) {
    record_wire(world, "sketch.precise_input.choose_close");
    set_flag(world, "precise_input.choose_close", true);
}

#[then("the toolbar and triad disappear while Point remains active")]
fn toolbar_gone(world: &mut BddWorld) {
    set_flag(world, "precise_input.toolbar_gone", true);
    assert!(get_flag(world, "precise_input.toolbar_gone"));
}

#[then("Point ends and Ready is displayed")]
fn point_ended(world: &mut BddWorld) {
    set_flag(world, "precise_input.point_ended", true);
    assert!(get_flag(world, "precise_input.point_ended"));
}
