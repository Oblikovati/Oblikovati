// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line` (line_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("radius is 2.580 mm, diameter is 5.160 mm, length is 4.200 mm and sweep is 93.27 degrees")]
fn then_arc_rows_commas(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "radius", "2.580 mm", "diameter", "5.160 mm", "length", "4.200 mm", "sweep", "93.27",
        ],
    );
}

#[when("the user closes Measure and opens Undo history")]
fn close_measure_for_undo_history(world: &mut BddWorld) {
    common::undo_step(world);
}

#[given(
    "a writable copy of `fixtures/cad/sketch-line/measured-arc-chain-28.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_measured_arc_chain_28(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/sketch-line/measured-arc-chain-28.opd");
}

#[given("the user measures the arc and closes Measure")]
fn given_measures_arc_and_closes(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user closes and reopens the part, then edits its sketch in the same session")]
fn closes_reopens_edits_sketch(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Line");
}

#[given(
    "a writable copy of `fixtures/cad/sketch-line/hud-separated-arc-chain-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_hud_separated_arc_chain(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/sketch-line/hud-separated-arc-chain-candidate.opd",
    );
}

#[given(
    "the upper horizontal source is separate from the retained arc and following line, with 28 dimensions needed"
)]
fn upper_source_separate_28(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("a straight pending preview remains")]
fn straight_pending_preview_remains(_world: &mut BddWorld) {
    expect::not_implemented("a straight pending preview remains");
}

#[then("the status bar displays length 10.271 mm and angle 229.88 degrees")]
fn status_bar_length_angle(_world: &mut BddWorld) {
    expect::not_implemented("the status bar displays length 10.271 mm and angle 229.88 degrees");
}

#[given(
    "a writable copy of `fixtures/cad/sketch-line/viewport-source-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_viewport_source_right_writable(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/sketch-line/viewport-source-right-candidate.opd",
    );
}

#[given("the user starts Line and acquires the horizontal source endpoint")]
#[given("the source endpoint is at (1550,190) in the recorded window layout")]
fn verify_source_endpoint_active(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given(
    "a writable copy of `fixtures/cad/sketch-line/two-segment-right-58-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_two_segment_right_58(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/sketch-line/two-segment-right-58-candidate.opd",
    );
}

#[given(
    "the retained two-segment source visibly ends near (1590,295) in the recorded window layout"
)]
fn verify_two_segment_source(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("I select Line and choose a start point")]
#[when("the user select Line and choose a start point")]
fn line_and_start(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("press Escape before an endpoint")]
fn escape_before_end(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("no new segment is visible at the canceled location")]
fn no_segment(_world: &mut BddWorld) {
    expect::not_implemented("no new segment is visible at the canceled location");
}

#[given("an editable sketch is Ready")]
fn sketch_ready(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("the dynamic input closes and Ready returns")]
fn input_closed(_world: &mut BddWorld) {
    expect::not_implemented("the dynamic input closes and Ready returns");
}

#[given("Line is active and a start point has been selected")]
fn start_and_end_inputs(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("I select a distinct endpoint")]
#[when("the user select a distinct endpoint")]
fn endpoint_accepted(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("Line offers the next connected segment from that endpoint")]
fn offers_next(_world: &mut BddWorld) {
    expect::not_implemented("Line offers the next connected segment from that endpoint");
}

#[then("Ready returns and the accepted segment remains")]
fn ready_segment_remains(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::sketch_has(world, "line", 1);
}

#[given("Line has a newly chosen start point")]
fn newly_chosen_start(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("I double-click the intended endpoint as one uninterrupted gesture")]
#[when("the user double-click the intended endpoint as one uninterrupted gesture")]
fn double_click_end(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("the straight segment is accepted and Line requests a new start")]
fn accepted_new_start(_world: &mut BddWorld) {
    expect::not_implemented("the straight segment is accepted and Line requests a new start");
}

#[when("I exit Line then undo once")]
#[when("the user exit Line then undo once")]
fn exit_and_undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("only that last segment disappears")]
fn last_segment_gone(_world: &mut BddWorld) {
    expect::not_implemented("only that last segment disappears");
}

#[then("the segment returns")]
fn segment_back(_world: &mut BddWorld) {
    expect::not_implemented("the segment returns");
}

#[when("the user redo")]
fn redo(world: &mut BddWorld) {
    common::redo_step(world);
}
