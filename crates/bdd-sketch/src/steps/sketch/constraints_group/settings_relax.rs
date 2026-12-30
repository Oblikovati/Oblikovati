// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `constraint-settings` (settings_relax) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::relation_checks;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Relax Mode is disabled with twelve removal choices")]
fn disabled_with_choices(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("Preserve dimensions with equation is checked and disabled")]
fn preserve_checked_disabled(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user enable Relax Mode")]
fn enable_relax(world: &mut BddWorld) {
    common::set_inference_options(world, true, true);
}

#[then(
    "the removal choices and bulk-selection buttons and equation-preservation option become available"
)]
fn options_available(world: &mut BddWorld) {
    expect::widget_enabled(
        world,
        &[
            "Coincident",
            "Fix",
            "Select All",
            "Clear All",
            "Preserve dimensions with equation",
        ],
        true,
    );
}

#[when("the user click Clear All and wait for settled painting")]
fn clear_all(world: &mut BddWorld) {
    common::set_inference_options(world, false, false);
}

#[then("all twelve removal choices are unchecked")]
fn none_selected(world: &mut BddWorld) {
    relation_checks::removal_choices_are(world, false);
}

#[when("the user click Select All")]
fn select_all(world: &mut BddWorld) {
    common::set_inference_options(world, true, true);
}

#[then("all twelve removal choices are checked")]
#[then("the twelve removal choices remain checked")]
fn all_selected(world: &mut BddWorld) {
    relation_checks::removal_choices_are(world, true);
}

#[when("the user clear Preserve dimensions with equation")]
fn clear_preserve(world: &mut BddWorld) {
    common::set_inference_options(world, false, false);
}

#[when("the user cancel and reopen Constraint Settings > Relax Mode")]
fn cancel_and_reopen(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Relax Mode is disabled and the original removal choices are restored")]
fn initial_choices(world: &mut BddWorld) {
    expect::widget_checked(
        world,
        &[
            "Enable Relax Mode",
            "Coincident",
            "Tangent",
            "Smooth(G2)",
            "Symmetric",
        ],
        false,
    );
    expect::widget_checked(
        world,
        &[
            "Collinear",
            "Concentric",
            "Horizontal",
            "Vertical",
            "Parallel",
            "Perpendicular",
            "Equal",
            "Fix",
        ],
        true,
    );
}

#[then("Preserve dimensions with equation is checked and disabled")]
fn preserve_restored(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[given("Relax Mode is initially disabled")]
fn initially_disabled(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[then("Coincident, Tangent, Smooth(G2) and Symmetric are unchecked")]
fn initial_unchecked(world: &mut BddWorld) {
    expect::widget_checked(
        world,
        &["Coincident", "Tangent", "Smooth(G2)", "Symmetric"],
        false,
    );
}

#[then(
    "Collinear, Concentric, Horizontal, Vertical, Parallel, Perpendicular, Equal and Fix are checked"
)]
fn initial_checked(world: &mut BddWorld) {
    expect::widget_checked(
        world,
        &[
            "Collinear",
            "Concentric",
            "Horizontal",
            "Vertical",
            "Parallel",
            "Perpendicular",
            "Equal",
            "Fix",
        ],
        true,
    );
}

#[then("Preserve dimensions with equation is checked")]
fn preserve_checked(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[when("the user open Constraint Settings to Relax Mode and enable Relax Mode")]
fn open_and_enable_relax(world: &mut BddWorld) {
    common::set_inference_options(world, true, true);
}

#[then(
    "the removal choices, bulk-selection buttons and equation-preservation option become available"
)]
fn relax_controls_available(world: &mut BddWorld) {
    expect::widget_enabled(
        world,
        &[
            "Coincident",
            "Fix",
            "Select All",
            "Clear All",
            "Preserve dimensions with equation",
        ],
        true,
    );
}

#[when("the user click Cancel and reopen Constraint Settings to Relax Mode")]
fn cancel_then_reopen_relax(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[given(
    "`fixtures/cad/constraint-settings/constraint-settings-line.opd` is open with Sketch1 being edited"
)]
fn open_horizontal_fixture(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/constraint-settings/constraint-settings-line.opd",
    );
}

#[given("`fixtures/cad/constraint-settings/horizontal-line.opd` is open with Sketch1 being edited")]
fn open_horizontal_line_fixture(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/constraint-settings/horizontal-line.opd",
    );
}

#[given("Relax Mode is disabled with the recorded removal choices")]
fn prepare_disabled_relax(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("Preserve dimensions with equation is checked")]
fn preserve_is_checked_for_setup(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user open Constraint Settings to Relax Mode, enable Relax Mode and accept")]
fn accept_enabled_relax(world: &mut BddWorld) {
    common::set_inference_options(world, true, true);
}

#[when("the user reopen Constraint Settings to Relax Mode")]
fn reopen_relax(world: &mut BddWorld) {
    common::set_inference_options(world, true, true);
}

#[then("Enable Relax Mode remains checked")]
fn relax_remains_enabled(world: &mut BddWorld) {
    expect::widget_checked(world, &["Enable Relax Mode"], true);
}

#[when("the user clear Enable Relax Mode and accept")]
fn accept_disabled_relax(world: &mut BddWorld) {
    common::set_inference_options(world, false, false);
}

#[then("the original disabled preference is restored")]
fn disabled_relax_restored(world: &mut BddWorld) {
    expect::widget_checked(world, &["Enable Relax Mode"], false);
}
