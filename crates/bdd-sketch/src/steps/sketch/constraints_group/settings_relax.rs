// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the page Relax Mode: `sketch/constraint-settings` 06, 09, and 10 (#4430).

use super::common;
use crate::steps::sketch::constraint_settings::{self as settings, BULK, RELAX};
use crate::steps::sketch::relation_checks::{self, REMOVAL};
use crate::world::BddWorld;
use cucumber::{given, then, when};

const ENABLE: &str = "Enable Relax Mode";
const KEEP: &str = "Preserve Dimensions With Equation";
/// Relax Mode does not remove these relations until the user selects them.
const KEPT: [&str; 4] = ["Coincident", "Tangent", "Smooth(G2)", "Symmetric"];

fn removed() -> Vec<&'static str> {
    let others = REMOVAL.into_iter().filter(|label| !KEPT.contains(label));
    others.collect()
}

#[given("Relax Mode is disabled with twelve removal choices")]
#[given("Relax Mode is disabled with the recorded removal choices")]
#[then("Relax Mode is disabled and the original removal choices are restored")]
fn starts_disabled(world: &mut BddWorld) {
    settings::open(world, RELAX);
    settings::are_checked(world, &[ENABLE], false);
    settings::are_enabled(world, &REMOVAL, false);
    settings::are_checked(world, &KEPT, false);
    settings::are_checked(world, &removed(), true);
}

#[given("Preserve dimensions with equation is checked and disabled")]
#[then("Preserve dimensions with equation is checked and disabled")]
fn equations_are_kept_and_wait(world: &mut BddWorld) {
    settings::are_enabled(world, &[KEEP], false);
    settings::are_checked(world, &[KEEP], true);
}

#[given("Preserve dimensions with equation is checked")]
#[then("Preserve dimensions with equation is checked")]
fn equations_are_kept(world: &mut BddWorld) {
    settings::are_checked(world, &[KEEP], true);
}

#[given("Relax Mode is initially disabled")]
fn is_off_at_first(world: &mut BddWorld) {
    settings::open(world, RELAX);
    settings::are_checked(world, &[ENABLE], false);
}

#[when("the user open Constraint Settings to Relax Mode and enable Relax Mode")]
fn open_and_enable(world: &mut BddWorld) {
    settings::open(world, RELAX);
    settings::set(world, ENABLE, true);
}

#[when("the user choose Relax Mode")]
fn choose_page(world: &mut BddWorld) {
    settings::open(world, RELAX);
}

#[then("Enable Relax Mode is unchecked and its dependent controls are disabled")]
fn is_off_with_its_fields(world: &mut BddWorld) {
    settings::are_checked(world, &[ENABLE], false);
    settings::are_enabled(world, &REMOVAL, false);
    settings::are_enabled(world, &BULK, false);
    settings::are_enabled(world, &[KEEP], false);
}

#[then(
    "the removal choices, bulk-selection buttons and equation-preservation option become available"
)]
fn fields_are_available(world: &mut BddWorld) {
    settings::are_enabled(world, &REMOVAL, true);
    settings::are_enabled(world, &BULK, true);
    settings::are_enabled(world, &[KEEP], true);
}

#[when("the user click Clear All and wait for settled painting")]
fn clear_all(world: &mut BddWorld) {
    settings::press(world, "Clear All");
}

#[when("the user click Select All")]
fn select_all(world: &mut BddWorld) {
    settings::press(world, "Select All");
}

#[then("all twelve removal choices are unchecked")]
fn no_choice_is_on(world: &mut BddWorld) {
    relation_checks::removal_choices_are(world, false);
}

#[then("all twelve removal choices are checked")]
#[then("the twelve removal choices remain checked")]
fn all_choices_are_on(world: &mut BddWorld) {
    relation_checks::removal_choices_are(world, true);
}

#[when("the user clear Preserve dimensions with equation")]
fn do_not_keep_equations(world: &mut BddWorld) {
    settings::set(world, KEEP, false);
}

#[when("the user click Cancel and reopen Constraint Settings to Relax Mode")]
fn cancel_and_reopen(world: &mut BddWorld) {
    settings::cancel(world);
    settings::reopen(world, RELAX);
}

#[then("Coincident, Tangent, Smooth(G2) and Symmetric are unchecked")]
fn four_are_kept(world: &mut BddWorld) {
    settings::are_checked(world, &KEPT, false);
}

#[then(
    "Collinear, Concentric, Horizontal, Vertical, Parallel, Perpendicular, Equal and Fix are checked"
)]
fn eight_are_removed(world: &mut BddWorld) {
    settings::are_checked(world, &removed(), true);
}

#[given("`fixtures/cad/constraint-settings/horizontal-line.opd` is open with Sketch1 being edited")]
fn open_horizontal_line_fixture(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/constraint-settings/horizontal-line.opd",
    );
}

#[when("the user open Constraint Settings to Relax Mode, enable Relax Mode and accept")]
fn accept_relax_mode(world: &mut BddWorld) {
    open_and_enable(world);
    settings::accept(world);
}

#[when("the user reopen Constraint Settings to Relax Mode")]
fn reopen_page(world: &mut BddWorld) {
    settings::reopen(world, RELAX);
}

#[then("Enable Relax Mode remains checked")]
fn is_still_on(world: &mut BddWorld) {
    settings::are_checked(world, &[ENABLE], true);
}

#[when("the user clear Enable Relax Mode and accept")]
fn accept_without_relax_mode(world: &mut BddWorld) {
    settings::set(world, ENABLE, false);
    settings::accept(world);
}

#[then("the original disabled preference is restored")]
fn is_off_again(world: &mut BddWorld) {
    settings::reopen(world, RELAX);
    settings::are_checked(world, &[ENABLE], false);
}
