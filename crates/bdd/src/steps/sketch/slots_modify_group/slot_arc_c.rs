// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-arc` (slot_arc_c) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user selects Slot Three Point Arc and click a start point")]
fn select_slot_arc_and_click_start(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[then("Select end of center arc appears with length and angle fields")]
fn select_end_with_length_and_angle(_world: &mut BddWorld) {
    expect::not_implemented("Select end of center arc appears with length and angle fields");
}

#[then("Ready returns without retained new slot or construction center arc")]
#[then("the partial input is discarded and Ready returns")]
fn ready_without_new_arc_slot(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the user starts Three Point Arc Slot and selects its start point")]
#[given("the user starts Three Point Arc Slot and selects the start of its center arc")]
fn given_start_arc_slot_and_select_start(world: &mut BddWorld) {
    common::seed_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user selects a distinct end point outside the dynamic input fields")]
#[when("the user clicks an endpoint on clear canvas outside the HUD")]
fn select_distinct_end_outside_hud(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[then("the prompt changes to Select point on center arc")]
#[then("the prompt advances to Select point on center arc")]
fn prompt_select_point_on_center_arc(world: &mut BddWorld) {
    expect::status(world, &["Select point on center arc"]);
}

#[given("the user starts Three Point Arc Slot and selects distinct start and end points")]
fn start_arc_slot_distinct_start_end(world: &mut BddWorld) {
    common::seed_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user selects a noncollinear point on the center arc")]
fn select_noncollinear_center_arc_point(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[then("no new slot boundaries or construction center arc remain")]
fn no_new_slot_boundaries_remain(_world: &mut BddWorld) {
    expect::not_implemented("no new slot boundaries or construction center arc remain");
}

#[given(
    "the command is waiting for the end of the center arc with length and angle fields visible"
)]
fn waiting_for_end_with_hud(world: &mut BddWorld) {
    common::seed_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user clicks a location inside the angle field")]
fn click_inside_angle_field(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the angle value is selected and the endpoint prompt remains")]
fn angle_selected_and_prompt_remains(_world: &mut BddWorld) {
    expect::not_implemented("the angle value is selected and the endpoint prompt remains");
}

#[given("Three Point Arc Slot is active")]
fn three_point_arc_slot_active(world: &mut BddWorld) {
    common::seed_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user selects distinct center-arc endpoints and a curvature point")]
fn select_endpoints_and_curvature(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[when("the user types 2 in the slot width field and press Enter")]
fn type_2_in_width_field_enter(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("a closed curved slot and a 2 width annotation appear")]
fn closed_curved_slot_and_2_annotation(_world: &mut BddWorld) {
    expect::not_implemented("a closed curved slot and a 2 width annotation appear");
}

#[then("the command requests the start of another center arc")]
fn select_start_of_center_arc_returns(_world: &mut BddWorld) {
    expect::not_implemented("the command requests the start of another center arc");
}

#[then("Select start of center arc returns")]
fn select_start_of_center_arc_returns_2(world: &mut BddWorld) {
    expect::status(world, &["Select start of center arc"]);
}

#[when("the user presses Escape and then Ctrl+Z")]
fn press_escape_and_then_ctrl_z(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the newly created slot and width annotation are removed")]
fn newly_created_slot_removed(_world: &mut BddWorld) {
    expect::not_implemented("the newly created slot and width annotation are removed");
}

#[then("the same slot and annotation return")]
fn same_slot_and_annotation_return(_world: &mut BddWorld) {
    expect::not_implemented("the same slot and annotation return");
}

#[when("the user types chord length 0 and press Return")]
fn type_chord_0_and_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("Select end of center arc remains active")]
fn select_end_remains_active(_world: &mut BddWorld) {
    expect::not_implemented("Select end of center arc remains active");
}

#[then("the command has not advanced to curvature or committed a new profile")]
fn not_advanced_or_committed(_world: &mut BddWorld) {
    expect::not_implemented("the command has not advanced to curvature or committed a new profile");
}

#[given(
    "the user starts Three Point Arc Slot, selects its start point and enters zero chord length"
)]
fn start_arc_slot_and_zero_chord(world: &mut BddWorld) {
    common::seed_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[given("the zero chord expression is rejected at the endpoint stage")]
fn zero_chord_rejected(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user presses Ctrl+A, enter 6 and press Tab")]
fn ctrl_a_enter_6_tab(world: &mut BddWorld) {
    common::tap_key_step(world, "Tab");
}

#[then("the chord length is locked at 6 mm and direction is focused")]
fn chord_locked_6_direction_focused(_world: &mut BddWorld) {
    expect::not_implemented("the chord length is locked at 6 mm and direction is focused");
}

#[then("Select point on center arc is active with a Radius input")]
fn point_on_center_arc_with_radius_input(_world: &mut BddWorld) {
    expect::not_implemented("Select point on center arc is active with a Radius input");
}

#[when("the user types 4 and press Return")]
fn type_4_and_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("Select point on slot is active")]
fn select_point_on_slot_active(_world: &mut BddWorld) {
    expect::not_implemented("Select point on slot is active");
}

#[then("the red zero remains and Select point on slot stays active")]
fn red_zero_remains_point_on_slot_active(_world: &mut BddWorld) {
    expect::not_implemented("the red zero remains and Select point on slot stays active");
}

#[when("the user presses Ctrl+A, replace width with 2 and press Return")]
fn ctrl_a_replace_width_2_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the contour remains and Ready returns")]
fn profile_remains_and_ready_returns(_world: &mut BddWorld) {
    expect::not_implemented("the contour remains and Ready returns");
}

#[when("the user activates Three Point Arc Slot and selects start and end points")]
fn activate_arc_slot_select_start_end(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[when("the user selects a curvature point below their requested chord")]
fn select_lower_curvature_point(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[when("the user types width 2 and press Return")]
fn type_width_2_and_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("a lower-bowing curved band with caps and a construction arc appears")]
fn lower_bowing_slot_appears(_world: &mut BddWorld) {
    expect::not_implemented("a lower-bowing curved band with caps and a construction arc appears");
}
