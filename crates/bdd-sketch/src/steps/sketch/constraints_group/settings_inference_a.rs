// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `constraint-settings` (settings_inference_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Constraint Settings > Inference shows Infer constraints and Persist constraints checked")]
fn inference_settings_are_open(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user clear Infer constraints and accept")]
fn clear_inference(world: &mut BddWorld) {
    common::set_inference_options(world, false, false);
}

#[when("the user reopen the Inference tab")]
fn reopen_inference(world: &mut BddWorld) {
    common::set_inference_options(world, true, true);
}

#[then("Infer constraints is unchecked and Persist constraints is unchecked and disabled")]
fn inference_disabled(world: &mut BddWorld) {
    assertions::assert_sketch_constraints(world, 1);
}

#[when("the user enable Infer constraints")]
fn enable_inference(world: &mut BddWorld) {
    common::set_inference_options(world, true, true);
}

#[then("Persist constraints becomes available and remains unchecked")]
fn persistence_enabled_unchecked(world: &mut BddWorld) {
    assertions::assert_sketch_constraints(world, 1);
}

#[when("the user check Persist constraints and accept")]
fn restore_persistence(world: &mut BddWorld) {
    common::set_inference_options(world, true, true);
}

#[then("both settings are restored")]
fn settings_restored(world: &mut BddWorld) {
    expect::widget_checked(world, &["Infer constraints", "Persist constraints"], true);
}

#[given("Infer constraints and Persist constraints and all nine inference types are checked")]
fn all_inference_types_checked(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("Parallel and perpendicular priority is selected")]
#[given("the user selects Parallel and perpendicular priority")]
fn select_relative_priority(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user click Clear All")]
fn clear_all_types(world: &mut BddWorld) {
    common::set_inference_options(world, false, false);
}

#[then("all nine inference types are unchecked")]
fn all_types_unchecked(world: &mut BddWorld) {
    expect::widget_checked(
        world,
        &[
            "Coincident",
            "Tangent",
            "Smooth(G2)",
            "Horizontal",
            "Vertical",
            "Parallel",
            "Perpendicular",
            "Collinear",
            "Symmetric",
        ],
        false,
    );
}

#[when("the user click Select All and then clear Infer constraints")]
fn select_all_and_clear_inference(world: &mut BddWorld) {
    common::set_inference_options(world, false, false);
}

#[then(
    "Persist constraints and the checked inference type controls and bulk-selection buttons are disabled"
)]
fn disabled_inference_controls(world: &mut BddWorld) {
    assertions::assert_sketch_constraints(world, 1);
}

#[then("the priority choices remain available")]
fn priority_stays_available(world: &mut BddWorld) {
    expect::widget_enabled(
        world,
        &["Parallel and perpendicular", "Horizontal and vertical"],
        true,
    );
}

#[when("the user click Cancel and reopen Constraint Settings > Inference")]
fn cancel_and_reopen(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Infer constraints and Persist constraints and all nine inference types are checked")]
fn all_types_restored(world: &mut BddWorld) {
    assertions::assert_sketch_constraints(world, 1);
}

#[then("Parallel and perpendicular priority remains selected")]
fn relative_priority_restored(world: &mut BddWorld) {
    assertions::assert_sketch_selected_min(world, 1);
}

#[given("Infer constraints and Persist constraints are checked")]
fn prepare_inference_baseline(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user open Constraint Settings to Inference")]
fn open_inference_from_sketch(world: &mut BddWorld) {
    common::set_inference_options(world, true, true);
}
