// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (core_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user opens Scale and selects the circle and its center")]
fn open_scale_select_circle_and_center(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Scale");
}

#[when("factor 2 is entered")]
fn enter_factor_2(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("a larger circle preview appears at the same visible center")]
fn larger_circle_preview_same_center(_world: &mut BddWorld) {
    expect::not_implemented("a larger circle preview appears at the same visible center");
}

#[then("the enlarged circle remains and Scale clears its factor field")]
fn enlarged_circle_remains_and_clears(_world: &mut BddWorld) {
    expect::not_implemented("the enlarged circle remains and Scale clears its factor field");
}

#[then("Scale closes")]
fn scale_closes(world: &mut BddWorld) {
    expect::panel_open(world, &["Scale"], false);
}

#[given(
    "separate writable copies of `fixtures/cad/scale/circle.opd` and `fixtures/cad/scale/ellipse.opd`"
)]
fn separate_circle_and_ellipse_fixtures(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/scale/circle.opd");
}

#[when("the user applies factor zero to the circle about its center")]
fn apply_zero_to_circle(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[when(
    "in separate ellipse trials applies factor one about its center and attempts negative one about the origin"
)]
fn ellipse_unit_and_negative_trials(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("zero is accepted with the circle outline absent and reversible history")]
fn zero_accepted_checked(_world: &mut BddWorld) {
    expect::not_implemented(
        "zero is accepted with the circle outline absent and reversible history",
    );
}

#[then("one is accepted without visible ellipse size or position change")]
fn one_accepted_checked(_world: &mut BddWorld) {
    expect::not_implemented("one is accepted without visible ellipse size or position change");
}

#[then("negative one appears red with Apply disabled")]
fn negative_one_red_disabled(_world: &mut BddWorld) {
    expect::not_implemented("negative one appears red with Apply disabled");
}

#[given("Scale is open without selected geometry")]
fn scale_open_without_selection(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Scale");
}

#[then("Scale closes without an applied scale")]
fn scale_closes_without_applied_scale(_world: &mut BddWorld) {
    expect::not_implemented("Scale closes without an applied scale");
}

#[given(
    "the user scales the circle about its center by factor 2 and finishes Scale in the current session"
)]
fn scale_circle_and_finish(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("an accepted center-based factor-two circle scale")]
fn accepted_factor_two_circle(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the smaller circle outline returns at the same visible center")]
fn smaller_circle_returns(_world: &mut BddWorld) {
    expect::not_implemented("the smaller circle outline returns at the same visible center");
}

#[then("the larger circle outline returns")]
fn larger_circle_returns(_world: &mut BddWorld) {
    expect::not_implemented("the larger circle outline returns");
}

#[when("Scale opens in the initial circle fixture")]
fn scale_opens_initial_circle(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("Precise Input and optimization are unchecked and Apply is disabled")]
fn initial_controls_unchecked_disabled(_world: &mut BddWorld) {
    expect::not_implemented("Precise Input and optimization are unchecked and Apply is disabled");
}

#[when("the circle and its center are selected")]
fn select_circle_and_center(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the factor field shows selected zero and Apply is available")]
fn factor_selected_zero_apply_available(_world: &mut BddWorld) {
    expect::not_implemented("the factor field shows selected zero and Apply is available");
}

#[given("the baseline circle is visible")]
#[given("the original-size circle is visible")]
fn baseline_circle_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open Scale and turn Precise Input off")]
fn open_scale_precise_off(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[when("the user select the circle and its center as base point")]
fn user_select_circle_and_center_base(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[when("the user enter factor 2")]
fn user_enter_factor_2(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("a larger live circle preview is visible")]
fn larger_live_circle_preview_visible(_world: &mut BddWorld) {
    expect::not_implemented("a larger live circle preview is visible");
}

#[then("Scale closes and the original-size circle outline returns")]
fn scale_closes_original_circle_returns(_world: &mut BddWorld) {
    expect::not_implemented("Scale closes and the original-size circle outline returns");
}

#[then("the transient point selector is dismissed separately")]
fn transient_selector_dismissed(_world: &mut BddWorld) {
    expect::not_implemented("the transient point selector is dismissed separately");
}
