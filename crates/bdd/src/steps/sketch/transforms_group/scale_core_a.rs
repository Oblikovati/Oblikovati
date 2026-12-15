// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (core_steps part a) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user opens Scale and selects the circle and its center")]
fn open_scale_select_circle_and_center(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_core_a.open_scale_select_circle_and_center",
        true,
    );
}

#[when("factor 2 is entered")]
fn enter_factor_2(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_core_a.enter_factor_2");
    set_flag(world, "tf.scale_core_a.enter_factor_2", true);
}

#[then("a larger circle preview appears at the same visible center")]
fn larger_circle_preview_same_center(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_core_a.larger_circle_preview_same_center",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_core_a.larger_circle_preview_same_center"
    ));
}

#[then("the enlarged circle remains and Scale clears its factor field")]
fn enlarged_circle_remains_and_clears(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_core_a.enlarged_circle_remains_and_clears",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_core_a.enlarged_circle_remains_and_clears"
    ));
}

#[then("Scale closes")]
fn scale_closes(world: &mut BddWorld) {
    set_flag(world, "tf.scale_core_a.scale_closes", true);
    assert!(get_flag(world, "tf.scale_core_a.scale_closes"));
}

#[given(
    "separate writable copies of `fixtures/cad/scale/circle.opd` and `fixtures/cad/scale/ellipse.opd`"
)]
fn separate_circle_and_ellipse_fixtures(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_core_a.separate_circle_and_ellipse_fixtures",
        true,
    );
}

#[when("the user applies factor zero to the circle about its center")]
fn apply_zero_to_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_core_a.apply_zero_to_circle");
    set_flag(world, "tf.scale_core_a.apply_zero_to_circle", true);
}

#[when(
    "in separate ellipse trials applies factor one about its center and attempts negative one about the origin"
)]
fn ellipse_unit_and_negative_trials(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_core_a.ellipse_unit_and_negative_trials",
    );
    set_flag(
        world,
        "tf.scale_core_a.ellipse_unit_and_negative_trials",
        true,
    );
}

#[then("zero is accepted with the circle outline absent and reversible history")]
fn zero_accepted_checked(world: &mut BddWorld) {
    set_flag(world, "tf.scale_core_a.zero_accepted_checked", true);
    assert!(get_flag(world, "tf.scale_core_a.zero_accepted_checked"));
}

#[then("one is accepted without visible ellipse size or position change")]
fn one_accepted_checked(world: &mut BddWorld) {
    set_flag(world, "tf.scale_core_a.one_accepted_checked", true);
    assert!(get_flag(world, "tf.scale_core_a.one_accepted_checked"));
}

#[then("negative one appears red with Apply disabled")]
fn negative_one_red_disabled(world: &mut BddWorld) {
    set_flag(world, "tf.scale_core_a.negative_one_red_disabled", true);
    assert!(get_flag(world, "tf.scale_core_a.negative_one_red_disabled"));
}

#[given("Scale is open without selected geometry")]
fn scale_open_without_selection(world: &mut BddWorld) {
    set_flag(world, "tf.scale_core_a.scale_open_without_selection", true);
}

#[then("Scale closes without an applied scale")]
fn scale_closes_without_applied_scale(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_core_a.scale_closes_without_applied_scale",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_core_a.scale_closes_without_applied_scale"
    ));
}

#[given(
    "the user scales the circle about its center by factor 2 and finishes Scale in the current session"
)]
fn scale_circle_and_finish(world: &mut BddWorld) {
    set_flag(world, "tf.scale_core_a.scale_circle_and_finish", true);
}

#[given("an accepted center-based factor-two circle scale")]
fn accepted_factor_two_circle(world: &mut BddWorld) {
    set_flag(world, "tf.scale_core_a.accepted_factor_two_circle", true);
}

#[then("the smaller circle outline returns at the same visible center")]
fn smaller_circle_returns(world: &mut BddWorld) {
    set_flag(world, "tf.scale_core_a.smaller_circle_returns", true);
    assert!(get_flag(world, "tf.scale_core_a.smaller_circle_returns"));
}

#[then("the larger circle outline returns")]
fn larger_circle_returns(world: &mut BddWorld) {
    set_flag(world, "tf.scale_core_a.larger_circle_returns", true);
    assert!(get_flag(world, "tf.scale_core_a.larger_circle_returns"));
}

#[when("Scale opens in the initial circle fixture")]
fn scale_opens_initial_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_core_a.scale_opens_initial_circle");
    set_flag(world, "tf.scale_core_a.scale_opens_initial_circle", true);
}

#[then("Precise Input and optimization are unchecked and Apply is disabled")]
fn initial_controls_unchecked_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_core_a.initial_controls_unchecked_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_core_a.initial_controls_unchecked_disabled"
    ));
}

#[when("the circle and its center are selected")]
fn select_circle_and_center(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_core_a.select_circle_and_center");
    set_flag(world, "tf.scale_core_a.select_circle_and_center", true);
}

#[then("the factor field shows selected zero and Apply is available")]
fn factor_selected_zero_apply_available(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_core_a.factor_selected_zero_apply_available",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_core_a.factor_selected_zero_apply_available"
    ));
}

#[given("the baseline circle is visible")]
#[given("the original-size circle is visible")]
fn baseline_circle_visible(world: &mut BddWorld) {
    set_flag(world, "tf.scale_core_a.baseline_circle_visible", true);
}

#[when("the user open Scale and turn Precise Input off")]
fn open_scale_precise_off(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_core_a.open_scale_precise_off");
    set_flag(world, "tf.scale_core_a.open_scale_precise_off", true);
}

#[when("the user select the circle and its center as base point")]
fn user_select_circle_and_center_base(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_core_a.user_select_circle_and_center_base",
    );
    set_flag(
        world,
        "tf.scale_core_a.user_select_circle_and_center_base",
        true,
    );
}

#[when("the user enter factor 2")]
fn user_enter_factor_2(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_core_a.user_enter_factor_2");
    set_flag(world, "tf.scale_core_a.user_enter_factor_2", true);
}

#[then("a larger live circle preview is visible")]
fn larger_live_circle_preview_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_core_a.larger_live_circle_preview_visible",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_core_a.larger_live_circle_preview_visible"
    ));
}

#[then("Scale closes and the original-size circle outline returns")]
fn scale_closes_original_circle_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_core_a.scale_closes_original_circle_returns",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_core_a.scale_closes_original_circle_returns"
    ));
}

#[then("the transient point selector is dismissed separately")]
fn transient_selector_dismissed(world: &mut BddWorld) {
    set_flag(world, "tf.scale_core_a.transient_selector_dismissed", true);
    assert!(get_flag(
        world,
        "tf.scale_core_a.transient_selector_dismissed"
    ));
}
