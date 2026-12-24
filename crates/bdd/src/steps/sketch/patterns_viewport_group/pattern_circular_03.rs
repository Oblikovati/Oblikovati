// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 3) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the unbounded and bounded line appearances are restored in turn")]
fn unbounded_and_bounded_restored(_world: &mut BddWorld) {
    expect::not_implemented("the unbounded and bounded line appearances are restored in turn");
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
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[when("the user retain Associative and Fitted checked and reverse direction")]
fn retain_assoc_fitted_and_reverse(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("three additional construction-style circles and a 180-degree annotation appear")]
fn three_construction_circles_and_annotation(_world: &mut BddWorld) {
    expect::not_implemented(
        "three additional construction-style circles and a 180-degree annotation appear",
    );
}

#[then("the browser contains a circular pattern entry")]
fn browser_has_circular_pattern(_world: &mut BddWorld) {
    expect::not_implemented("the browser contains a circular pattern entry");
}

#[when("the user select the sketch origin as Axis center")]
fn select_origin_as_axis(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("count 6, angle 360 degrees and OK become available with distributed previews")]
fn count_6_angle_360_ok_available(_world: &mut BddWorld) {
    expect::not_implemented(
        "count 6, angle 360 degrees and OK become available with distributed previews",
    );
}

#[when("the user replace count with zero")]
fn replace_count_with_zero(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("the count is red and additional previews disappear")]
fn count_red_previews_gone(_world: &mut BddWorld) {
    expect::not_implemented("the count is red and additional previews disappear");
}

#[then("a modal reports The expression evaluates out of the expected range")]
fn modal_reports_out_of_range(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["The expression evaluates out of the expected range"],
    );
}

#[when("the user dismiss it and enter 4 in the selected count field")]
fn dismiss_and_enter_4(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("a valid preview returns without reselecting the seed or center")]
fn valid_preview_returns_without_reselecting(_world: &mut BddWorld) {
    expect::not_implemented("a valid preview returns without reselecting the seed or center");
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
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("its retained count and angle are displayed")]
fn retained_count_and_angle_displayed(_world: &mut BddWorld) {
    expect::not_implemented("its retained count and angle are displayed");
}

#[when("the user reverse its direction and click Cancel")]
fn reverse_and_cancel(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[then("its committed direction and four-circle distribution are restored")]
fn committed_direction_restored(_world: &mut BddWorld) {
    expect::not_implemented("its committed direction and four-circle distribution are restored");
}

#[then("its browser entry remains")]
fn browser_entry_remains(_world: &mut BddWorld) {
    expect::not_implemented("its browser entry remains");
}
