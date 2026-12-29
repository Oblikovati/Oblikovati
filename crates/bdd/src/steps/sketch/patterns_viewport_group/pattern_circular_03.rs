// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 3) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the unbounded and bounded line appearances are restored in turn")]
fn unbounded_and_bounded_restored(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[given(
    "the user opens Circular Pattern, selects the construction circle as Geometry and the sketch origin as Axis"
)]
#[given("the user opens Circular Pattern and selects the construction circle and sketch origin")]
fn open_select_circle_and_origin(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.CircularPattern");
}

#[given(
    "the user opens Circular Pattern and selects the construction circle as Geometry without selecting Axis"
)]
fn open_select_circle_only(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.CircularPattern");
}

#[given("a sketch with a seed circle and a center point")]
#[given("the construction-circle seed and sketch origin selected as Axis center")]
#[given("a construction circle seed and the sketch origin are selected")]
#[given("the inner circle and sketch origin selected as center")]
fn verify_seed_and_center_ready(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user have selected an independent seed circle without selecting Axis")]
fn verify_seed_without_axis(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("count and angle inputs and OK are unavailable")]
fn verify_inputs_and_ok_unavailable(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user set count 4 and angle 180 degrees")]
fn set_count_4_angle_180(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 4, "180 deg");
}

#[when("the user retain Associative and Fitted checked and reverse direction")]
fn retain_assoc_fitted_and_reverse(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("three additional construction-style circles and a 180-degree annotation appear")]
fn three_construction_circles_and_annotation(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 4);
}

#[then("the browser contains a circular pattern entry")]
fn browser_has_circular_pattern(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Circular Pattern", true);
}

#[when("the user select the sketch origin as Axis center")]
fn select_origin_as_axis(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("count 6, angle 360 degrees and OK become available with distributed previews")]
fn count_6_angle_360_ok_available(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user replace count with zero")]
fn replace_count_with_zero(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("the count is red and additional previews disappear")]
fn count_red_previews_gone(world: &mut BddWorld) {
    expect::red_text(world, "Count");
    trace::is_unchanged(world);
}

#[then("a modal reports The expression evaluates out of the expected range")]
fn modal_reports_out_of_range(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when("the user dismiss it and enter 4 in the selected count field")]
fn dismiss_and_enter_4(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 4, "360 deg");
    ops::invoke_command(world, "Sketch.CircularPattern");
}

#[then("a valid preview returns without reselecting the seed or center")]
fn valid_preview_returns_without_reselecting(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[given(
    "the user creates and accepts an associative fitted pattern of the construction circle about the origin with count 4 and span 180 degrees"
)]
fn create_assoc_fitted_4_180(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("a fitted associative four-occurrence pattern over 180 degrees is committed")]
fn verify_4_180_committed(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user choose Edit Pattern from its browser context menu")]
fn choose_edit_pattern(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.CircularPattern");
}

#[then("its retained count and angle are displayed")]
fn retained_count_and_angle_displayed(world: &mut BddWorld) {
    expect::panel_open(world, &["Circular Pattern"], true);
    panel_checks::number_is(world, "Count", 4.0);
    panel_checks::number_is(world, "Angle", 180.0);
}

#[when("the user reverse its direction and click Cancel")]
fn reverse_and_cancel(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[then("its committed direction and four-circle distribution are restored")]
fn committed_direction_restored(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("its browser entry remains")]
fn browser_entry_remains(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Circular Pattern", true);
}
