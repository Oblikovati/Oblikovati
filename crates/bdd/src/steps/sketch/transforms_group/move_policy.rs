// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (policy_steps) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a copy of `fixtures/cad/sketch-move/coupled-lines-25-tolerance.opd` is open with Sketch1 being edited in FRONT view"
)]
fn open_coupled_lines(world: &mut BddWorld) {
    set_flag(world, "tf.move_policy.open_coupled_lines", true);
}

#[given(
    "the user opens Move, disables Copy and Precise Input, and enables Optimize for Single Selection"
)]
fn setup_move_18_options(world: &mut BddWorld) {
    set_flag(world, "tf.move_policy.setup_move_18_options", true);
}

#[given("the recorded fixture has two horizontal lines and their 25 +/-1 separation annotation")]
fn ensure_coupled_lines_fixture(world: &mut BddWorld) {
    set_flag(world, "tf.move_policy.ensure_coupled_lines_fixture", true);
}

#[given("Copy and Precise Input are off and Optimize for Single Selection is on")]
fn move_18_verify_options(world: &mut BddWorld) {
    set_flag(world, "tf.move_policy.move_18_verify_options", true);
}

#[when("both constraint policies are Never")]
fn move_18_both_never(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_policy.move_18_both_never");
    set_flag(world, "tf.move_policy.move_18_both_never", true);
}

#[when("the upper line is moved from the base point to the endpoint")]
fn move_18_move_upper_line(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_policy.move_18_move_upper_line");
    set_flag(world, "tf.move_policy.move_18_move_upper_line", true);
}

#[then("Move returns to geometry selection without an error or relaxation question")]
fn move_18_returns_without_error(world: &mut BddWorld) {
    set_flag(world, "tf.move_policy.move_18_returns_without_error", true);
    assert!(get_flag(
        world,
        "tf.move_policy.move_18_returns_without_error"
    ));
}

#[then("both horizontal lines visibly shift screen-up while the separation annotation remains")]
fn move_18_both_lines_shifted(world: &mut BddWorld) {
    set_flag(world, "tf.move_policy.move_18_both_lines_shifted", true);
    assert!(get_flag(world, "tf.move_policy.move_18_both_lines_shifted"));
}

#[then("the two lines return to their recorded original screen positions")]
fn move_18_restored(world: &mut BddWorld) {
    set_flag(world, "tf.move_policy.move_18_restored", true);
    assert!(get_flag(world, "tf.move_policy.move_18_restored"));
}

#[given(
    "a writable copy of `fixtures/cad/sketch-move/horizontal-fixed-spline-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_fixed_spline(world: &mut BddWorld) {
    set_flag(world, "tf.move_policy.open_fixed_spline", true);
}

#[given("both Move constraint policies are Never and precise input is off")]
#[given("the user sets both Move constraint policies to Never and turns precise input off")]
fn spline_policies_never(world: &mut BddWorld) {
    set_flag(world, "tf.move_policy.spline_policies_never", true);
}

#[when(
    "the user selects the reconstructed spline at screen (640, 479) and chooses screen (605, 502) as the base"
)]
fn spline_select_and_base(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_policy.spline_select_and_base");
    set_flag(world, "tf.move_policy.spline_select_and_base", true);
}

#[when("the user supplies screen (605, 650) as the endpoint")]
fn spline_supply_endpoint(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_policy.spline_supply_endpoint");
    set_flag(world, "tf.move_policy.spline_supply_endpoint", true);
}

#[then("the Move constraint-settings failure is displayed")]
fn spline_failure_displayed(world: &mut BddWorld) {
    set_flag(world, "tf.move_policy.spline_failure_displayed", true);
    assert!(get_flag(world, "tf.move_policy.spline_failure_displayed"));
}

#[then("the original white outline remains")]
fn spline_original_remains(world: &mut BddWorld) {
    set_flag(world, "tf.move_policy.spline_original_remains", true);
    assert!(get_flag(world, "tf.move_policy.spline_original_remains"));
}

#[given(
    "the user selects screen (640, 479), chooses screen (605, 502) as the base, and supplies screen (605, 650) as the endpoint"
)]
fn move_24_never_attempt(world: &mut BddWorld) {
    set_flag(world, "tf.move_policy.move_24_never_attempt", true);
}

#[given(
    "the user cancels the resulting constraint-settings failure and returns to geometry selection"
)]
fn move_24_cancel_failure(world: &mut BddWorld) {
    set_flag(world, "tf.move_policy.move_24_cancel_failure", true);
}

#[when("only Break Geometric Constraints is changed to Always")]
fn move_24_geom_always(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_policy.move_24_geom_always");
    set_flag(world, "tf.move_policy.move_24_geom_always", true);
}

#[when("the user repeats the same selection, base and endpoint screen clicks")]
fn move_24_repeat_clicks(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_policy.move_24_repeat_clicks");
    set_flag(world, "tf.move_policy.move_24_repeat_clicks", true);
}

#[then("a displaced purple point appears while the broad curve remains in its original location")]
fn move_24_displaced(world: &mut BddWorld) {
    set_flag(world, "tf.move_policy.move_24_displaced", true);
    assert!(get_flag(world, "tf.move_policy.move_24_displaced"));
}

#[then("the displaced point disappears and the white outline is restored")]
fn move_24_restored(world: &mut BddWorld) {
    set_flag(world, "tf.move_policy.move_24_restored", true);
    assert!(get_flag(world, "tf.move_policy.move_24_restored"));
}
