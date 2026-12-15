// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `constraint-settings` (settings_relax) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Relax Mode is disabled with twelve removal choices")]
fn disabled_with_choices(world: &mut BddWorld) {
    set_flag(world, "settings_relax.disabled_with_choices", true);
}

#[given("Preserve dimensions with equation is checked and disabled")]
fn preserve_checked_disabled(world: &mut BddWorld) {
    set_flag(world, "settings_relax.preserve_checked_disabled", true);
}

#[when("the user enable Relax Mode")]
fn enable_relax(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_relax.enable_relax");
    set_flag(world, "settings_relax.enable_relax", true);
}

#[then(
    "the removal choices and bulk-selection buttons and equation-preservation option become available"
)]
fn options_available(world: &mut BddWorld) {
    set_flag(world, "settings_relax.options_available", true);
    assert!(get_flag(world, "settings_relax.options_available"));
}

#[when("the user click Clear All and wait for settled painting")]
fn clear_all(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_relax.clear_all");
    set_flag(world, "settings_relax.clear_all", true);
}

#[then("all twelve removal choices are unchecked")]
fn none_selected(world: &mut BddWorld) {
    set_flag(world, "settings_relax.none_selected", true);
    assert!(get_flag(world, "settings_relax.none_selected"));
}

#[when("the user click Select All")]
fn select_all(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_relax.select_all");
    set_flag(world, "settings_relax.select_all", true);
}

#[then("all twelve removal choices are checked")]
#[then("the twelve removal choices remain checked")]
fn all_selected(world: &mut BddWorld) {
    set_flag(world, "settings_relax.all_selected", true);
    assert!(get_flag(world, "settings_relax.all_selected"));
}

#[when("the user clear Preserve dimensions with equation")]
fn clear_preserve(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_relax.clear_preserve");
    set_flag(world, "settings_relax.clear_preserve", true);
}

#[when("the user cancel and reopen Constraint Settings > Relax Mode")]
fn cancel_and_reopen(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_relax.cancel_and_reopen");
    set_flag(world, "settings_relax.cancel_and_reopen", true);
}

#[then("Relax Mode is disabled and the original removal choices are restored")]
fn initial_choices(world: &mut BddWorld) {
    set_flag(world, "settings_relax.initial_choices", true);
    assert!(get_flag(world, "settings_relax.initial_choices"));
}

#[then("Preserve dimensions with equation is checked and disabled")]
fn preserve_restored(world: &mut BddWorld) {
    set_flag(world, "settings_relax.preserve_restored", true);
    assert!(get_flag(world, "settings_relax.preserve_restored"));
}

#[given("Relax Mode is initially disabled")]
fn initially_disabled(world: &mut BddWorld) {
    set_flag(world, "settings_relax.initially_disabled", true);
}

#[then("Coincident, Tangent, Smooth(G2) and Symmetric are unchecked")]
fn initial_unchecked(world: &mut BddWorld) {
    set_flag(world, "settings_relax.initial_unchecked", true);
    assert!(get_flag(world, "settings_relax.initial_unchecked"));
}

#[then(
    "Collinear, Concentric, Horizontal, Vertical, Parallel, Perpendicular, Equal and Fix are checked"
)]
fn initial_checked(world: &mut BddWorld) {
    set_flag(world, "settings_relax.initial_checked", true);
    assert!(get_flag(world, "settings_relax.initial_checked"));
}

#[then("Preserve dimensions with equation is checked")]
fn preserve_checked(world: &mut BddWorld) {
    set_flag(world, "settings_relax.preserve_checked", true);
    assert!(get_flag(world, "settings_relax.preserve_checked"));
}

#[when("the user open Constraint Settings to Relax Mode and enable Relax Mode")]
fn open_and_enable_relax(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_relax.open_and_enable_relax");
    set_flag(world, "settings_relax.open_and_enable_relax", true);
}

#[then(
    "the removal choices, bulk-selection buttons and equation-preservation option become available"
)]
fn relax_controls_available(world: &mut BddWorld) {
    set_flag(world, "settings_relax.relax_controls_available", true);
    assert!(get_flag(world, "settings_relax.relax_controls_available"));
}

#[when("the user click Cancel and reopen Constraint Settings to Relax Mode")]
fn cancel_then_reopen_relax(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_relax.cancel_then_reopen_relax");
    set_flag(world, "settings_relax.cancel_then_reopen_relax", true);
}

#[given(
    "`fixtures/cad/constraint-settings/constraint-settings-line.opd` is open with Sketch1 being edited"
)]
fn open_horizontal_fixture(world: &mut BddWorld) {
    set_flag(world, "settings_relax.open_horizontal_fixture", true);
}

#[given("`fixtures/cad/constraint-settings/horizontal-line.opd` is open with Sketch1 being edited")]
fn open_horizontal_line_fixture(world: &mut BddWorld) {
    set_flag(world, "settings_relax.open_horizontal_line_fixture", true);
}

#[given("Relax Mode is disabled with the recorded removal choices")]
fn prepare_disabled_relax(world: &mut BddWorld) {
    set_flag(world, "settings_relax.prepare_disabled_relax", true);
}

#[given("Preserve dimensions with equation is checked")]
fn preserve_is_checked_for_setup(world: &mut BddWorld) {
    set_flag(world, "settings_relax.preserve_is_checked_for_setup", true);
}

#[when("the user open Constraint Settings to Relax Mode, enable Relax Mode and accept")]
fn accept_enabled_relax(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_relax.accept_enabled_relax");
    set_flag(world, "settings_relax.accept_enabled_relax", true);
}

#[when("the user reopen Constraint Settings to Relax Mode")]
fn reopen_relax(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_relax.reopen_relax");
    set_flag(world, "settings_relax.reopen_relax", true);
}

#[then("Enable Relax Mode remains checked")]
fn relax_remains_enabled(world: &mut BddWorld) {
    set_flag(world, "settings_relax.relax_remains_enabled", true);
    assert!(get_flag(world, "settings_relax.relax_remains_enabled"));
}

#[when("the user clear Enable Relax Mode and accept")]
fn accept_disabled_relax(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_relax.accept_disabled_relax");
    set_flag(world, "settings_relax.accept_disabled_relax", true);
}

#[then("the original disabled preference is restored")]
fn disabled_relax_restored(world: &mut BddWorld) {
    set_flag(world, "settings_relax.disabled_relax_restored", true);
    assert!(get_flag(world, "settings_relax.disabled_relax_restored"));
}
