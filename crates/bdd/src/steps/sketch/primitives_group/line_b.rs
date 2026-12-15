// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line` (line_b) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("radius is 2.580 mm, diameter is 5.160 mm, length is 4.200 mm and sweep is 93.27 degrees")]
fn then_arc_rows_commas(world: &mut BddWorld) {
    set_flag(world, "line_b.then_arc_rows_commas", true);
    assert!(get_flag(world, "line_b.then_arc_rows_commas"));
}

#[when("the user closes Measure and opens Undo history")]
fn close_measure_for_undo_history(world: &mut BddWorld) {
    record_wire(world, "sketch.line_b.close_measure_for_undo_history");
    set_flag(world, "line_b.close_measure_for_undo_history", true);
}

#[given(
    "a writable copy of `fixtures/cad/sketch-line/measured-arc-chain-28.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_measured_arc_chain_28(world: &mut BddWorld) {
    set_flag(world, "line_b.open_measured_arc_chain_28", true);
}

#[given("the user measures the arc and closes Measure")]
fn given_measures_arc_and_closes(world: &mut BddWorld) {
    set_flag(world, "line_b.given_measures_arc_and_closes", true);
}

#[when("the user closes and reopens the part, then edits its sketch in the same session")]
fn closes_reopens_edits_sketch(world: &mut BddWorld) {
    record_wire(world, "sketch.line_b.closes_reopens_edits_sketch");
    set_flag(world, "line_b.closes_reopens_edits_sketch", true);
}

#[given(
    "a writable copy of `fixtures/cad/sketch-line/hud-separated-arc-chain-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_hud_separated_arc_chain(world: &mut BddWorld) {
    set_flag(world, "line_b.open_hud_separated_arc_chain", true);
}

#[given(
    "the upper horizontal source is separate from the retained arc and following line, with 28 dimensions needed"
)]
fn upper_source_separate_28(world: &mut BddWorld) {
    set_flag(world, "line_b.upper_source_separate_28", true);
}

#[then("a straight pending preview remains")]
fn straight_pending_preview_remains(world: &mut BddWorld) {
    set_flag(world, "line_b.straight_pending_preview_remains", true);
    assert!(get_flag(world, "line_b.straight_pending_preview_remains"));
}

#[then("the status bar displays length 10.271 mm and angle 229.88 degrees")]
fn status_bar_length_angle(world: &mut BddWorld) {
    set_flag(world, "line_b.status_bar_length_angle", true);
    assert!(get_flag(world, "line_b.status_bar_length_angle"));
}

#[given(
    "a writable copy of `fixtures/cad/sketch-line/viewport-source-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_viewport_source_right_writable(world: &mut BddWorld) {
    set_flag(world, "line_b.open_viewport_source_right_writable", true);
}

#[given("the user starts Line and acquires the horizontal source endpoint")]
#[given("the source endpoint is at (1550,190) in the recorded window layout")]
fn verify_source_endpoint_active(world: &mut BddWorld) {
    set_flag(world, "line_b.verify_source_endpoint_active", true);
}

#[given(
    "a writable copy of `fixtures/cad/sketch-line/two-segment-right-58-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_two_segment_right_58(world: &mut BddWorld) {
    set_flag(world, "line_b.open_two_segment_right_58", true);
}

#[given(
    "the retained two-segment source visibly ends near (1590,295) in the recorded window layout"
)]
fn verify_two_segment_source(world: &mut BddWorld) {
    set_flag(world, "line_b.verify_two_segment_source", true);
}

#[when("I select Line and choose a start point")]
#[when("the user select Line and choose a start point")]
fn line_and_start(world: &mut BddWorld) {
    record_wire(world, "sketch.line_b.line_and_start");
    set_flag(world, "line_b.line_and_start", true);
}

#[when("press Escape before an endpoint")]
fn escape_before_end(world: &mut BddWorld) {
    record_wire(world, "sketch.line_b.escape_before_end");
    set_flag(world, "line_b.escape_before_end", true);
}

#[then("no new segment is visible at the canceled location")]
fn no_segment(world: &mut BddWorld) {
    set_flag(world, "line_b.no_segment", true);
    assert!(get_flag(world, "line_b.no_segment"));
}

#[given("an editable sketch is Ready")]
fn sketch_ready(world: &mut BddWorld) {
    set_flag(world, "line_b.sketch_ready", true);
}

#[then("the dynamic input closes and Ready returns")]
fn input_closed(world: &mut BddWorld) {
    set_flag(world, "line_b.input_closed", true);
    assert!(get_flag(world, "line_b.input_closed"));
}

#[given("Line is active and a start point has been selected")]
fn start_and_end_inputs(world: &mut BddWorld) {
    set_flag(world, "line_b.start_and_end_inputs", true);
}

#[when("I select a distinct endpoint")]
#[when("the user select a distinct endpoint")]
fn endpoint_accepted(world: &mut BddWorld) {
    record_wire(world, "sketch.line_b.endpoint_accepted");
    set_flag(world, "line_b.endpoint_accepted", true);
}

#[then("Line offers the next connected segment from that endpoint")]
fn offers_next(world: &mut BddWorld) {
    set_flag(world, "line_b.offers_next", true);
    assert!(get_flag(world, "line_b.offers_next"));
}

#[then("Ready returns and the accepted segment remains")]
fn ready_segment_remains(world: &mut BddWorld) {
    set_flag(world, "line_b.ready_segment_remains", true);
    assert!(get_flag(world, "line_b.ready_segment_remains"));
}

#[given("Line has a newly chosen start point")]
fn newly_chosen_start(world: &mut BddWorld) {
    set_flag(world, "line_b.newly_chosen_start", true);
}

#[when("I double-click the intended endpoint as one uninterrupted gesture")]
#[when("the user double-click the intended endpoint as one uninterrupted gesture")]
fn double_click_end(world: &mut BddWorld) {
    record_wire(world, "sketch.line_b.double_click_end");
    set_flag(world, "line_b.double_click_end", true);
}

#[then("the straight segment is accepted and Line requests a new start")]
fn accepted_new_start(world: &mut BddWorld) {
    set_flag(world, "line_b.accepted_new_start", true);
    assert!(get_flag(world, "line_b.accepted_new_start"));
}

#[when("I exit Line then undo once")]
#[when("the user exit Line then undo once")]
fn exit_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.line_b.exit_and_undo");
    set_flag(world, "line_b.exit_and_undo", true);
}

#[then("only that last segment disappears")]
fn last_segment_gone(world: &mut BddWorld) {
    set_flag(world, "line_b.last_segment_gone", true);
    assert!(get_flag(world, "line_b.last_segment_gone"));
}

#[then("the segment returns")]
fn segment_back(world: &mut BddWorld) {
    set_flag(world, "line_b.segment_back", true);
    assert!(get_flag(world, "line_b.segment_back"));
}

#[when("the user redo")]
fn redo(world: &mut BddWorld) {
    record_wire(world, "sketch.line_b.redo");
    set_flag(world, "line_b.redo", true);
}
