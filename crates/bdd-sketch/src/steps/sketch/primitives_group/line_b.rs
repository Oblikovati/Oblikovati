// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line` (line_b) Cucumber steps (#4306).

use super::super::{measure_tool, shared::close_and_reopen};
use super::{common, line_arc_history, line_draw, line_fixture, line_status, rect_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{gherkin::Step, given, then, when};
use oblikovati_bdd_core::steps::sketch::splines_ellipse_group::equation_tool;

#[then("radius is 2.580 mm, diameter is 5.160 mm, length is 4.200 mm and sweep is 93.27 degrees")]
fn then_arc_rows_commas(world: &mut BddWorld) {
    line_fixture::arc_is_measured(world);
}

#[when("the user closes Measure and opens Undo history")]
fn close_measure_for_undo_history(world: &mut BddWorld) {
    measure_tool::close(world);
    line_arc_history::open_history(world);
}

#[given(
    "a writable copy of `fixtures/cad/sketch-line/measured-arc-chain-28.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_measured_arc_chain_28(world: &mut BddWorld, step: &Step) {
    rect_tool::open_step_fixture(world, step);
}

#[given("the user measures the arc and closes Measure")]
fn given_measures_arc_and_closes(world: &mut BddWorld) {
    line_fixture::measure_arc(world);
    measure_tool::close(world);
}

#[when("the user closes and reopens the part, then edits its sketch in the same session")]
fn closes_reopens_edits_sketch(world: &mut BddWorld) {
    close_and_reopen(world, "Sketch1");
}

#[given(
    "a writable copy of `fixtures/cad/sketch-line/hud-separated-arc-chain-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_hud_separated_arc_chain(world: &mut BddWorld, step: &Step) {
    rect_tool::open_step_fixture(world, step);
}

#[given(
    "the upper horizontal source is separate from the retained arc and following line, with 28 dimensions needed"
)]
fn upper_source_separate_28(world: &mut BddWorld) {
    expect::dimensions_needed(world, 28);
    expect::sketch_has(world, "arc", 1);
    expect::sketch_has(world, "line", 2);
}

#[then("a straight pending preview remains")]
fn straight_pending_preview_remains(world: &mut BddWorld) {
    line_status::is_pending(world);
}

#[then("the status bar displays length 10.271 mm and angle 229.88 degrees")]
fn status_bar_length_angle(world: &mut BddWorld) {
    line_status::has_recorded_sizes(world);
}

#[given(
    "a writable copy of `fixtures/cad/sketch-line/viewport-source-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_viewport_source_right_writable(world: &mut BddWorld, step: &Step) {
    rect_tool::open_step_fixture(world, step);
}

#[given("the user starts Line and acquires the horizontal source endpoint")]
fn start_at_source(world: &mut BddWorld) {
    line_draw::start_at_line(world, 0);
}

#[given("the source endpoint is at (1550,190) in the recorded window layout")]
fn source_endpoint_is_noted(world: &mut BddWorld) {
    line_draw::starts_at_source(world);
}

#[given(
    "a writable copy of `fixtures/cad/sketch-line/two-segment-right-58-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_two_segment_right_58(world: &mut BddWorld, step: &Step) {
    rect_tool::open_step_fixture(world, step);
}

#[given(
    "the retained two-segment source visibly ends near (1590,295) in the recorded window layout"
)]
fn verify_two_segment_source(world: &mut BddWorld) {
    expect::dimensions_needed(world, 58);
    expect::sketch_has(world, "line", 2);
}

#[when("I select Line and choose a start point")]
#[when("the user select Line and choose a start point")]
fn line_and_start(world: &mut BddWorld) {
    line_draw::start_at_first(world);
}

#[when("press Escape before an endpoint")]
fn escape_before_end(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("no new segment is visible at the canceled location")]
fn no_segment(world: &mut BddWorld) {
    line_draw::added(world, 0);
}

#[given("an editable sketch is Ready")]
fn sketch_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("the dynamic input closes and Ready returns")]
fn input_closed(world: &mut BddWorld) {
    line_draw::ended(world);
}

#[given("Line is active and a start point has been selected")]
fn start_and_end_inputs(world: &mut BddWorld) {
    line_draw::start_at_first(world);
}

#[when("I select a distinct endpoint")]
#[when("the user select a distinct endpoint")]
fn endpoint_accepted(world: &mut BddWorld) {
    line_draw::click_end(world);
}

#[then("Line offers the next connected segment from that endpoint")]
fn offers_next(world: &mut BddWorld) {
    line_draw::asks_for_next(world);
    line_draw::point_away(world);
}

#[then("Ready returns and the accepted segment remains")]
fn ready_segment_remains(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    line_draw::added(world, 1);
}

#[given("Line has a newly chosen start point")]
fn newly_chosen_start(world: &mut BddWorld) {
    expect::text_shown(world, &["Select end of line"]);
    line_draw::added(world, 0);
}

#[when("I double-click the intended endpoint as one uninterrupted gesture")]
#[when("the user double-click the intended endpoint as one uninterrupted gesture")]
fn double_click_end(world: &mut BddWorld) {
    line_draw::double_click_end(world);
}

#[then("the straight segment is accepted and Line requests a new start")]
fn accepted_new_start(world: &mut BddWorld) {
    line_draw::added(world, 1);
    line_draw::asks_for_start(world);
}

#[when("I exit Line then undo once")]
#[when("the user exit Line then undo once")]
fn exit_and_undo(world: &mut BddWorld) {
    rect_tool::leave_and_undo(world);
}

#[then("only that last segment disappears")]
fn last_segment_gone(world: &mut BddWorld) {
    line_draw::added(world, 0);
}

#[then("the segment returns")]
fn segment_back(world: &mut BddWorld) {
    match equation_tool::states(world).is_empty() {
        true => line_draw::added(world, 1),
        // The segment of the scenario is an equation curve.
        false => equation_tool::is_at(world, 0),
    }
}

#[when("the user redo")]
fn redo(world: &mut BddWorld) {
    common::redo_step(world);
}
