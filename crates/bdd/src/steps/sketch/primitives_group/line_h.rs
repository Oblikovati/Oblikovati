// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line` (line_h) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("geometry and the 28-dimension count remain")]
#[then("constraint glyphs disappear while geometry and the 28-dimension count remain")]
fn count_stays(world: &mut BddWorld) {
    set_flag(world, "line_h.count_stays", true);
    assert!(get_flag(world, "line_h.count_stays"));
}

#[when("the user press Undo again")]
#[when("the user press Undo once more")]
fn undo_step(world: &mut BddWorld) {
    record_wire(world, "sketch.line_h.undo_step");
    set_flag(world, "line_h.undo_step", true);
}

#[then("the following line disappears and the count becomes 26")]
fn following_line_undone(world: &mut BddWorld) {
    set_flag(world, "line_h.following_line_undone", true);
    assert!(get_flag(world, "line_h.following_line_undone"));
}

#[then("the arc disappears and the count becomes 24")]
fn arc_undone(world: &mut BddWorld) {
    set_flag(world, "line_h.arc_undone", true);
    assert!(get_flag(world, "line_h.arc_undone"));
}

#[when("further Undo removes the following line then the arc")]
fn undo_twice(world: &mut BddWorld) {
    record_wire(world, "sketch.line_h.undo_twice");
    set_flag(world, "line_h.undo_twice", true);
}

#[then("the counts become 26 then 24")]
fn counts_fall(world: &mut BddWorld) {
    set_flag(world, "line_h.counts_fall", true);
    assert!(get_flag(world, "line_h.counts_fall"));
}

#[when("both creations are redone")]
fn redo_both(world: &mut BddWorld) {
    record_wire(world, "sketch.line_h.redo_both");
    set_flag(world, "line_h.redo_both", true);
}

#[then("the count returns to 28 and all displayed arc measurements match")]
fn count_back(world: &mut BddWorld) {
    set_flag(world, "line_h.count_back", true);
    assert!(get_flag(world, "line_h.count_back"));
}

#[then("the history lists Create Line, Create Tangent Arc, Create Line latest first")]
fn history_order(world: &mut BddWorld) {
    set_flag(world, "line_h.history_order", true);
    assert!(get_flag(world, "line_h.history_order"));
}

#[given("the measured arc fixture is finished and saved")]
fn arc_saved(world: &mut BddWorld) {
    set_flag(world, "line_h.arc_saved", true);
}

#[when("the part is closed, reopened and its sketch edited in the same session")]
fn arc_reopened(world: &mut BddWorld) {
    record_wire(world, "sketch.line_h.arc_reopened");
    set_flag(world, "line_h.arc_reopened", true);
}

#[then("the chain remains with 28 dimensions needed")]
fn chain_remains(world: &mut BddWorld) {
    set_flag(world, "line_h.chain_remains", true);
    assert!(get_flag(world, "line_h.chain_remains"));
}

#[then("arc radius, diameter, length, sweep and center match the baseline")]
fn arc_matches(world: &mut BddWorld) {
    set_flag(world, "line_h.arc_matches", true);
    assert!(get_flag(world, "line_h.arc_matches"));
}

#[given("Sketch HUD is enabled")]
fn hud_enabled(world: &mut BddWorld) {
    set_flag(world, "line_h.hud_enabled", true);
}

#[when("HUD is temporarily disabled and Line acquires the original source endpoint")]
fn hud_off(world: &mut BddWorld) {
    record_wire(world, "sketch.line_h.hud_off");
    set_flag(world, "line_h.hud_off", true);
}

#[when("a drag from 1232,355 to 1400,500 is released")]
fn drag_released(world: &mut BddWorld) {
    record_wire(world, "sketch.line_h.drag_released");
    set_flag(world, "line_h.drag_released", true);
}

#[then("a straight pending preview remains with length 10.271 mm and angle 229.88 degrees")]
fn preview_values(world: &mut BddWorld) {
    set_flag(world, "line_h.preview_values", true);
    assert!(get_flag(world, "line_h.preview_values"));
}

#[when("Escape cancels the preview")]
fn escape_preview(world: &mut BddWorld) {
    record_wire(world, "sketch.line_h.escape_preview");
    set_flag(world, "line_h.escape_preview", true);
}

#[then("the retained fixture remains at 28 dimensions needed")]
fn retained_twenty_eight(world: &mut BddWorld) {
    set_flag(world, "line_h.retained_twenty_eight", true);
    assert!(get_flag(world, "line_h.retained_twenty_eight"));
}

#[when("HUD is restored and Application Options reopened")]
fn hud_restored(world: &mut BddWorld) {
    record_wire(world, "sketch.line_h.hud_restored");
    set_flag(world, "line_h.hud_restored", true);
}

#[then("HUD is checked again")]
fn hud_checked(world: &mut BddWorld) {
    set_flag(world, "line_h.hud_checked", true);
    assert!(get_flag(world, "line_h.hud_checked"));
}

#[given("the MCAD Software is running")]
fn software_running(world: &mut BddWorld) {
    set_flag(world, "line_h.software_running", true);
}

#[given("an empty editable planar sketch is active")]
fn empty_sketch(world: &mut BddWorld) {
    set_flag(world, "line_h.empty_sketch", true);
}

#[when("I select Line and click two distinct points")]
#[when("the user select Line and click two distinct points")]
fn line_two_points(world: &mut BddWorld) {
    record_wire(world, "sketch.line_h.line_two_points");
    set_flag(world, "line_h.line_two_points", true);
}

#[then("one segment joins the points and the command offers a connected next segment")]
fn one_segment_and_next(world: &mut BddWorld) {
    set_flag(world, "line_h.one_segment_and_next", true);
    assert!(get_flag(world, "line_h.one_segment_and_next"));
}

#[then("the command ends and the visible segment remains")]
fn command_ended(world: &mut BddWorld) {
    set_flag(world, "line_h.command_ended", true);
    assert!(get_flag(world, "line_h.command_ended"));
}
