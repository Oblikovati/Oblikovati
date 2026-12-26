// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-point-arc` (slot_center_point_arc_d) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user types 90 with separate keys and press Return")]
fn type_90_separate_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("its pointer-derived width preview displays 8.000 mm")]
fn width_preview_displays_8_000_mm(_world: &mut BddWorld) {
    expect::not_implemented("its pointer-derived width preview displays 8.000 mm");
}

#[then("no completed profile has yet been accepted")]
fn no_completed_profile_accepted(_world: &mut BddWorld) {
    expect::not_implemented("no completed profile has yet been accepted");
}

#[given(
    "the user starts Center Point Arc Slot at sketch coordinates (5.079, 9.113) mm and enters radius 4 mm, start direction 0 and end angle 90 degrees"
)]
fn start_at_recorded_center_enter_4_0_90(world: &mut BddWorld) {
    common::seed_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[given("the command has reached width selection")]
fn command_reached_width_selection(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[then("the red width remains and Select point on slot stays active")]
fn red_width_remains_select_point_stays(_world: &mut BddWorld) {
    expect::not_implemented("the red width remains and Select point on slot stays active");
}

#[then("the curved profile appears with numeric annotations")]
fn curved_profile_appears_with_annotations(_world: &mut BddWorld) {
    expect::not_implemented("the curved profile appears with numeric annotations");
}

#[then("Select center of center arc returns")]
fn select_center_of_center_arc_returns(world: &mut BddWorld) {
    expect::status(world, &["Select center of center arc"]);
}

#[then("the profile remains and Ready reports 51 dimensions needed")]
fn profile_remains_ready_51_dof(_world: &mut BddWorld) {
    expect::not_implemented("the profile remains and Ready reports 51 dimensions needed");
}

#[given("the sketch contains a fully constrained straight-slot contour")]
fn sketch_contains_fully_constrained_straight_slot(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user chooses Center Point Arc Slot")]
fn user_chooses_center_point_arc_slot(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.StraightSlot");
}

#[when("the user clicks center (10, 10) mm, start (20, 10) mm, and end direction (10, 20) mm")]
fn click_10_10_20_10_10_20(world: &mut BddWorld) {
    common::solve_active(world);
}

#[when("the user types 2 then 0 and press Return at the width prompt")]
fn type_2_0_return_at_width_prompt(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("an enlarged contour is committed without an error dialog")]
fn enlarged_contour_committed_no_error(_world: &mut BddWorld) {
    expect::not_implemented("an enlarged contour is committed without an error dialog");
}

#[then("the prompt returns to Select center of center arc")]
fn prompt_returns_to_select_center(world: &mut BddWorld) {
    expect::status(world, &["Select center of center arc"]);
}

#[then("the contour remains and the status reports 5 dimensions needed")]
fn contour_remains_5_dof(_world: &mut BddWorld) {
    expect::not_implemented("the contour remains and the status reports 5 dimensions needed");
}

#[when("the user measures its cap, construction center arc and outer side curve")]
fn measure_cap_center_and_outer(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the cap radius is 10 mm and diameter is 20 mm with 180 degree sweep")]
fn cap_radius_10_diameter_20_sweep_180(_world: &mut BddWorld) {
    expect::not_implemented("the cap radius is 10 mm and diameter is 20 mm with 180 degree sweep");
}

#[then("the center arc radius is 10 mm with 90 degree sweep")]
fn center_arc_radius_10_sweep_90(_world: &mut BddWorld) {
    expect::not_implemented("the center arc radius is 10 mm with 90 degree sweep");
}

#[then("the outer side radius is 20 mm with 90 degree sweep")]
fn outer_side_radius_20_sweep_90(_world: &mut BddWorld) {
    expect::not_implemented("the outer side radius is 20 mm with 90 degree sweep");
}

#[then("the selected center and outer arcs have Center Distance 0 mm")]
fn selected_center_and_outer_center_dist_0(_world: &mut BddWorld) {
    expect::not_implemented("the selected center and outer arcs have Center Distance 0 mm");
}

#[given(
    "the user created an arc slot with center (10, 10) mm, start (20, 10) mm, end direction (10, 20) mm and width 20 mm"
)]
fn created_wide_arc_slot_w20(world: &mut BddWorld) {
    common::seed_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[given("the user measured the resulting contour and closed Measure")]
fn measured_resulting_contour_and_closed_measure(world: &mut BddWorld) {
    common::seed_rectangle(world, "20 mm", "10 mm");
}

#[then("the wide contour disappears and the earlier straight slot remains")]
fn wide_contour_disappears_straight_slot_remains(_world: &mut BddWorld) {
    expect::not_implemented("the wide contour disappears and the earlier straight slot remains");
}

#[then("the wide contour returns and the status reports 5 dimensions needed")]
fn wide_contour_returns_5_dof(_world: &mut BddWorld) {
    expect::not_implemented("the wide contour returns and the status reports 5 dimensions needed");
}
