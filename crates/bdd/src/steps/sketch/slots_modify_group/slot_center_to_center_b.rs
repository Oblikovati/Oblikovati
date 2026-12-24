// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-to-center` (slot_center_to_center_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user selects Center to Center Slot and supply two centers and a width point")]
fn select_and_place_pointer_slot(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[then(
    "a closed-looking slot with straight sides, rounded caps and construction centerline remains"
)]
fn verify_slot_topology(_world: &mut BddWorld) {
    expect::not_implemented(
        "a closed-looking slot with straight sides, rounded caps and construction centerline remains",
    );
}

#[then("tangent and parallel glyphs are visible at commitment")]
fn verify_tangent_and_parallel_glyphs(_world: &mut BddWorld) {
    expect::not_implemented("tangent and parallel glyphs are visible at commitment");
}

#[given("the user starts Center to Center Slot and selects two distinct centers")]
fn start_and_select_two_centers(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user accepts the width")]
fn accept_width_pointer(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[then("the command returns to Select start center point")]
fn returns_to_start_center(world: &mut BddWorld) {
    expect::status(world, &["Select start center point"]);
}

#[then("the accepted profile remains and Ready is shown")]
fn accepted_profile_and_ready(_world: &mut BddWorld) {
    expect::not_implemented("the accepted profile remains and Ready is shown");
}

#[when("the user starts Center to Center Slot and select its start center")]
fn start_and_select_start_center(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[then("the prompt changes to Select end center point")]
fn prompt_select_end_center(world: &mut BddWorld) {
    expect::status(world, &["Select end center point"]);
}

#[then("Ready returns without a retained slot or centerline")]
fn ready_without_slot(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns without a retained slot or centerline");
}

#[then("the solver readout remains 186 dimensions needed")]
fn readout_remains_186(_world: &mut BddWorld) {
    expect::not_implemented("the solver readout remains 186 dimensions needed");
}

#[given("the user starts Center to Center Slot and selects its start center")]
#[given("the user starts Center to Center Slot and selects a start center")]
fn given_start_and_select_start_center(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user selects a distinct end center")]
fn select_distinct_end_center(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[then("the prompt changes to Select point on slot with one size field")]
fn prompt_point_on_slot_one_field(world: &mut BddWorld) {
    expect::status(world, &["Select point on slot with one size field"]);
}

#[then("the partial profile and centerline are discarded")]
fn partial_discarded(_world: &mut BddWorld) {
    expect::not_implemented("the partial profile and centerline are discarded");
}

#[then("the baseline solver readout returns")]
fn baseline_readout_returns(_world: &mut BddWorld) {
    expect::not_implemented("the baseline solver readout returns");
}

#[given("the user starts Center to Center Slot")]
fn given_start_slot(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user selects the start and end centers")]
fn when_select_start_and_end(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[when("the user presses 3 and Enter in the point-on-slot field separately")]
fn press_3_and_enter_separately(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the slot and construction centerline are committed")]
fn slot_and_centerline_committed(_world: &mut BddWorld) {
    expect::not_implemented("the slot and construction centerline are committed");
}

#[when("the user presses Escape and Ctrl+Z")]
fn escape_and_undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the new slot disappears and the readout returns from 190 to 186")]
fn slot_disappears_190_to_186(_world: &mut BddWorld) {
    expect::not_implemented("the new slot disappears and the readout returns from 190 to 186");
}

#[then("the slot and centerline return with readout 190")]
fn slot_returns_with_190(_world: &mut BddWorld) {
    expect::not_implemented("the slot and centerline return with readout 190");
}

#[given(
    "the user creates a Center to Center Slot with width 3 mm and exits the command in this session"
)]
fn create_width_3_slot_and_exit(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the user undoes and redoes the creation")]
fn undo_and_redo_creation(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user opens Measure and select the cap as a Curve away from point snaps")]
fn open_measure_select_cap(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}
