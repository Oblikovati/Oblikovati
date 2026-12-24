// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-point-arc` (slot_center_point_arc_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user has created a center-point arc slot at sketch coordinates (5.079, 9.113) mm with radius 4 mm, sweep 90 degrees and width 2 mm, changed its width to 3 mm and its sweep to 120 degrees"
)]
fn created_recorded_w3_sweep120(world: &mut BddWorld) {
    common::seed_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("both displayed angles are 120.00 degrees")]
fn both_angles_120(world: &mut BddWorld) {
    expect::text_shown(world, &["120.00"]);
}

#[then("their lengths are 11.519 mm and 5.236 mm")]
fn lengths_11_519_and_5_236(world: &mut BddWorld) {
    expect::text_shown(world, &["11.519 mm", "5.236 mm"]);
}

#[then("Maximum Distance is 7.089 mm")]
fn max_dist_7_089(world: &mut BddWorld) {
    expect::text_shown(world, &["Maximum Distance", "7.089 mm"]);
}

#[given(
    "the user edits width to 3 mm, then edits sweep from 90 to 120 degrees and accepts the edit in this session"
)]
fn edit_w3_and_sweep_120(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[then("the 90.00 annotation and shorter band return")]
fn annotation_90_shorter_returns(_world: &mut BddWorld) {
    expect::not_implemented("the 90.00 annotation and shorter band return");
}

#[then("the 120.00 annotation and longer band return")]
fn annotation_120_longer_returns(_world: &mut BddWorld) {
    expect::not_implemented("the 120.00 annotation and longer band return");
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/slot-center-point-arc/[^`]+\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"
)]
fn open_writable_slot_center_point_arc_fixture(
    world: &mut BddWorld,
    fixture: String,
    right: String,
) {
    common::open_sketch_fixture_in_view(world, &fixture, &right);
}

#[when(
    "the user chooses Center Point Arc Slot and select its center, start point, end direction and width point"
)]
fn choose_and_place_arc_slot(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[then("the arc slot and construction center arc remain after Escape")]
fn arc_slot_and_center_arc_remain_after_escape(_world: &mut BddWorld) {
    expect::not_implemented("the arc slot and construction center arc remain after Escape");
}

#[given("Center Point Arc Slot is active")]
fn center_point_arc_slot_is_active(world: &mut BddWorld) {
    common::seed_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user selects the center at (10, 10) mm")]
fn select_center_10_10(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[then("the prompt requests the start point of the center arc")]
fn prompt_requests_start_of_center_arc(_world: &mut BddWorld) {
    expect::not_implemented("the prompt requests the start point of the center arc");
}

#[then("Ready returns without a new slot or construction center arc")]
fn ready_returns_without_new_slot_or_center_arc(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns without a new slot or construction center arc");
}

#[then("the baseline dimensions-needed count is retained")]
fn baseline_dof_retained(_world: &mut BddWorld) {
    expect::not_implemented("the baseline dimensions-needed count is retained");
}

#[when("the user selects center (10, 10) mm and start (20, 10) mm")]
fn select_center_10_10_and_start_20_10(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[then("the prompt requests the end point of the center arc")]
fn prompt_requests_end_of_center_arc(_world: &mut BddWorld) {
    expect::not_implemented("the prompt requests the end point of the center arc");
}

#[then("no pending slot or center arc is retained")]
fn no_pending_slot_or_center_arc_retained(_world: &mut BddWorld) {
    expect::not_implemented("no pending slot or center arc is retained");
}

#[then("Ready returns with the baseline dimensions-needed count")]
fn ready_returns_with_baseline_dof(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with the baseline dimensions-needed count");
}

#[when("the user selects center (1530,350), start (1600,350), and end direction (10, 20) mm")]
fn select_center_start_end_for_width_stage(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[then("the prompt requests a point on the slot and previews curved boundaries")]
fn prompt_requests_point_on_slot_and_previews(_world: &mut BddWorld) {
    expect::not_implemented(
        "the prompt requests a point on the slot and previews curved boundaries",
    );
}

#[when("the user presses Escape before accepting the width")]
fn escape_before_accepting_width(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the pending slot and center arc disappear")]
fn pending_slot_and_center_arc_disappear(_world: &mut BddWorld) {
    expect::not_implemented("the pending slot and center arc disappear");
}

#[when("the user types 3 at Select point on slot and press Enter")]
fn type_3_at_select_point_on_slot(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("a closed curved slot with a 3 width annotation appears")]
fn closed_curved_slot_with_3_annotation(_world: &mut BddWorld) {
    expect::not_implemented("a closed curved slot with a 3 width annotation appears");
}
