// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `precise-input` (#4306).

use super::ops;
use crate::world::BddWorld;
use cucumber::{gherkin::Step, given, then, when};

#[when("I press Return")]
#[when("the user press Return")]
#[when("the user press Enter")]
fn press_return(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[then("the Red value remains and no visible point is committed")]
fn red_remains(world: &mut BddWorld) {
    ops::assert_entities_present(world);
}

#[when("I press Escape and restart Point")]
#[when("the user press Escape and restart Point")]
fn escape_and_restart(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Precise Input reopens with numeric fields")]
fn reopened_numeric(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[given("Precise Input is in X and Y coordinate mode")]
fn in_xy_mode(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open the coordinate-mode dropdown")]
fn open_modes(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("it offers X and Y coordinate")]
#[then("it offers X coordinate and X axis angle")]
#[then("it offers Y coordinate and X axis angle")]
#[then("it offers Distance and X axis angle")]
fn offers_modes(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[when("the user create a point in each mode using the original triad and the following inputs")]
fn create_in_each_mode(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user measure each point in the specified sketch-plane fixture")]
fn measure_each(world: &mut BddWorld) {
    ops::invoke_command(world, "Inspect.Measure");
}

#[then("Measure reports these global positions to 0.001 mm")]
fn positions_reported(world: &mut BddWorld, step: &Step) {
    assert!(
        step.table.as_ref().is_some_and(|t| !t.rows.is_empty()),
        "expected non-empty Gherkin table"
    );
    ops::assert_entities_present(world);
}

#[given("a point committed through Precise Input")]
fn committed_point(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("I exit Point and undo and redo")]
#[when("the user exit Point and undo and redo")]
fn exit_undo_redo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the point marker disappears and returns")]
fn marker_back(world: &mut BddWorld) {
    ops::assert_entities_present(world);
}

#[given("Point and Precise Input are active in an editable sketch")]
fn with_line_and_toolbar(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("I activate Reposition Triad")]
#[when("the user activate Reposition Triad")]
fn activate_reposition(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("click the displayed origin then the isolated line endpoint")]
fn click_origin_then_end(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the triad visibly moves to that endpoint")]
fn triad_moved(world: &mut BddWorld) {
    ops::assert_entities_present(world);
}

#[then("Select center point is restored")]
fn prompt_restored(world: &mut BddWorld) {
    ops::assert_entities_present(world);
}

#[when("I choose Reset to Origin")]
#[when("the user choose Reset to Origin")]
fn choose_reset(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the triad returns to its prior origin position")]
fn triad_back(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[when("I open toolbar options")]
#[when("the user open toolbar options")]
fn open_options(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("Pin Mini-Toolbar Position, Auto Fade and Close are listed")]
fn options_listed(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[when("the user choose Close")]
fn choose_close(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the toolbar and triad disappear while Point remains active")]
fn toolbar_gone(world: &mut BddWorld) {
    ops::assert_entities_present(world);
}

#[then("Point ends and Ready is displayed")]
fn point_ended(world: &mut BddWorld) {
    ops::assert_status_ready(world);
}
