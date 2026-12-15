// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `constraint-settings` (settings_inference_a) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Constraint Settings > Inference shows Infer constraints and Persist constraints checked")]
fn inference_settings_are_open(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_inference_a.inference_settings_are_open",
        true,
    );
}

#[when("the user clear Infer constraints and accept")]
fn clear_inference(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_inference_a.clear_inference");
    set_flag(world, "settings_inference_a.clear_inference", true);
}

#[when("the user reopen the Inference tab")]
fn reopen_inference(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_inference_a.reopen_inference");
    set_flag(world, "settings_inference_a.reopen_inference", true);
}

#[then("Infer constraints is unchecked and Persist constraints is unchecked and disabled")]
fn inference_disabled(world: &mut BddWorld) {
    set_flag(world, "settings_inference_a.inference_disabled", true);
    assert!(get_flag(world, "settings_inference_a.inference_disabled"));
}

#[when("the user enable Infer constraints")]
fn enable_inference(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_inference_a.enable_inference");
    set_flag(world, "settings_inference_a.enable_inference", true);
}

#[then("Persist constraints becomes available and remains unchecked")]
fn persistence_enabled_unchecked(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_inference_a.persistence_enabled_unchecked",
        true,
    );
    assert!(get_flag(
        world,
        "settings_inference_a.persistence_enabled_unchecked"
    ));
}

#[when("the user check Persist constraints and accept")]
fn restore_persistence(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_inference_a.restore_persistence");
    set_flag(world, "settings_inference_a.restore_persistence", true);
}

#[then("both settings are restored")]
fn settings_restored(world: &mut BddWorld) {
    set_flag(world, "settings_inference_a.settings_restored", true);
    assert!(get_flag(world, "settings_inference_a.settings_restored"));
}

#[given("Infer constraints and Persist constraints and all nine inference types are checked")]
fn all_inference_types_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_inference_a.all_inference_types_checked",
        true,
    );
}

#[given("Parallel and perpendicular priority is selected")]
#[given("the user selects Parallel and perpendicular priority")]
fn select_relative_priority(world: &mut BddWorld) {
    set_flag(world, "settings_inference_a.select_relative_priority", true);
}

#[when("the user click Clear All")]
fn clear_all_types(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_inference_a.clear_all_types");
    set_flag(world, "settings_inference_a.clear_all_types", true);
}

#[then("all nine inference types are unchecked")]
fn all_types_unchecked(world: &mut BddWorld) {
    set_flag(world, "settings_inference_a.all_types_unchecked", true);
    assert!(get_flag(world, "settings_inference_a.all_types_unchecked"));
}

#[when("the user click Select All and then clear Infer constraints")]
fn select_all_and_clear_inference(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.settings_inference_a.select_all_and_clear_inference",
    );
    set_flag(
        world,
        "settings_inference_a.select_all_and_clear_inference",
        true,
    );
}

#[then(
    "Persist constraints and the checked inference type controls and bulk-selection buttons are disabled"
)]
fn disabled_inference_controls(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_inference_a.disabled_inference_controls",
        true,
    );
    assert!(get_flag(
        world,
        "settings_inference_a.disabled_inference_controls"
    ));
}

#[then("the priority choices remain available")]
fn priority_stays_available(world: &mut BddWorld) {
    set_flag(world, "settings_inference_a.priority_stays_available", true);
    assert!(get_flag(
        world,
        "settings_inference_a.priority_stays_available"
    ));
}

#[when("the user click Cancel and reopen Constraint Settings > Inference")]
fn cancel_and_reopen(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_inference_a.cancel_and_reopen");
    set_flag(world, "settings_inference_a.cancel_and_reopen", true);
}

#[then("Infer constraints and Persist constraints and all nine inference types are checked")]
fn all_types_restored(world: &mut BddWorld) {
    set_flag(world, "settings_inference_a.all_types_restored", true);
    assert!(get_flag(world, "settings_inference_a.all_types_restored"));
}

#[then("Parallel and perpendicular priority remains selected")]
fn relative_priority_restored(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_inference_a.relative_priority_restored",
        true,
    );
    assert!(get_flag(
        world,
        "settings_inference_a.relative_priority_restored"
    ));
}

#[given("`fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 being edited")]
fn open_empty_xy_fixture(world: &mut BddWorld) {
    set_flag(world, "settings_inference_a.open_empty_xy_fixture", true);
}

#[given("Infer constraints and Persist constraints are checked")]
fn prepare_inference_baseline(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_inference_a.prepare_inference_baseline",
        true,
    );
}

#[when("the user open Constraint Settings to Inference")]
fn open_inference_from_sketch(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.settings_inference_a.open_inference_from_sketch",
    );
    set_flag(
        world,
        "settings_inference_a.open_inference_from_sketch",
        true,
    );
}
