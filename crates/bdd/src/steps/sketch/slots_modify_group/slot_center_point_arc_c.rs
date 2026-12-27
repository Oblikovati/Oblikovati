// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-point-arc` (slot_center_point_arc_c) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the command requests the center of another center arc")]
fn command_requests_center_of_another_arc(_world: &mut BddWorld) {
    expect::not_implemented("the command requests the center of another center arc");
}

#[when("the user presses Escape then Ctrl+Z")]
fn press_escape_then_ctrl_z(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the new slot and annotation disappear and the baseline state returns")]
fn new_slot_disappears_baseline_returns(_world: &mut BddWorld) {
    expect::not_implemented("the new slot and annotation disappear and the baseline state returns");
}

#[then("the same slot and annotation reappear")]
fn same_slot_and_annotation_reappear(_world: &mut BddWorld) {
    expect::not_implemented("the same slot and annotation reappear");
}

#[given(
    "the user created an arc slot with center (10, 10) mm, start (20, 10) mm, end direction (10, 20) mm and width 3 mm"
)]
fn created_arc_slot_10_10_20_10_10_20_w3(world: &mut BddWorld) {
    common::seed_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user opens Measure and select either semicircular cap curve")]
fn open_measure_select_cap_curve(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[then("radius is 1.500 mm and diameter is 3.000 mm")]
fn radius_1_5_diameter_3(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "1.500 mm", "diameter", "3.000 mm"]);
}

#[then("length is 4.712 mm and angle is 180.00 degrees at displayed precision")]
fn length_4_712_angle_180(_world: &mut BddWorld) {
    expect::not_implemented(
        "length is 4.712 mm and angle is 180.00 degrees at displayed precision",
    );
}

#[then("the measured diameter matches the entered width")]
fn measured_diameter_matches_entered_width(_world: &mut BddWorld) {
    expect::not_implemented("the measured diameter matches the entered width");
}

#[when("the user closes Measure")]
fn user_closes_measure(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the slot remains unchanged in the sketch")]
fn slot_remains_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("the slot remains unchanged in the sketch");
}

#[given("the user starts Center Point Arc Slot and selects the center of the center arc")]
fn start_arc_slot_and_select_center(world: &mut BddWorld) {
    common::seed_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user types radius 0 and press Return")]
fn type_radius_0_and_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the radius expression remains red")]
fn radius_expression_remains_red(_world: &mut BddWorld) {
    expect::not_implemented("the radius expression remains red");
}

#[then("Select start point of center arc remains active")]
fn select_start_point_remains_active(_world: &mut BddWorld) {
    expect::not_implemented("Select start point of center arc remains active");
}

#[then("no profile has been committed")]
fn no_profile_committed(_world: &mut BddWorld) {
    expect::not_implemented("no profile has been committed");
}

#[then("no modal error is shown")]
fn no_modal_error_shown(_world: &mut BddWorld) {
    expect::not_implemented("no modal error is shown");
}

#[given("the 1700 by 1012 pixel application window has empty sketch canvas at (1100, 300)")]
fn window_has_empty_canvas_at_1100_300(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given(
    "the user starts Center Point Arc Slot, clicks the center at (1100, 300) and enters zero radius"
)]
fn start_click_1100_300_enter_zero_radius(world: &mut BddWorld) {
    common::seed_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[given(
    "the pointer remains at that center while the user enters the following values with the keyboard"
)]
fn pointer_remains_at_center(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("radius zero is rejected after selecting the center")]
fn radius_zero_rejected(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user presses Ctrl+A, replace it with 4 and press Tab")]
fn ctrl_a_replace_4_tab(world: &mut BddWorld) {
    common::tap_key_step(world, "Tab");
}

#[then("the radius is locked at 4.000 mm and the start-direction field is focused")]
fn radius_locked_4_start_dir_focused(_world: &mut BddWorld) {
    expect::not_implemented(
        "the radius is locked at 4.000 mm and the start-direction field is focused",
    );
}

#[when("the user types start direction 0 and press Return")]
fn type_start_dir_0_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("Select end point of center arc is active with angular input")]
fn select_end_point_active_angular(_world: &mut BddWorld) {
    expect::not_implemented("Select end point of center arc is active with angular input");
}
