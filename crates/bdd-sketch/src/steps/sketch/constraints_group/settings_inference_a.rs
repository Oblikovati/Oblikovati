// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the page Inference: `sketch/constraint-settings` 01 and 03 (#4430).

use crate::steps::expect;
use crate::steps::sketch::constraint_settings::{
    self as settings, BULK, INFER, INFERENCE, PERSIST,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

const TYPES: [&str; 9] = [
    "Horizontal",
    "Vertical",
    "Parallel",
    "Perpendicular",
    "Intersection",
    "Midpoint",
    "On Curve",
    "Tangent",
    "Coincident",
];
const RELATIVE: &str = "Parallel and Perpendicular";
const AXIAL: &str = "Horizontal and Vertical";

#[given("Infer constraints and Persist constraints are checked")]
fn both_are_on(world: &mut BddWorld) {
    settings::open(world, INFERENCE);
    settings::are_checked(world, &[INFER, PERSIST], true);
    settings::cancel(world);
}

#[when("the user open Constraint Settings to Inference")]
fn open_page(world: &mut BddWorld) {
    settings::open(world, INFERENCE);
}

#[when("the user choose Inference")]
fn choose_page(world: &mut BddWorld) {
    settings::open(world, INFERENCE);
}

#[when("the user clear Infer constraints and accept")]
fn accept_without_inference(world: &mut BddWorld) {
    settings::set(world, INFER, false);
    settings::accept(world);
}

#[when("the user reopen the Inference tab")]
fn reopen_page(world: &mut BddWorld) {
    settings::reopen(world, INFERENCE);
}

#[then("Infer constraints is unchecked")]
fn inference_is_off(world: &mut BddWorld) {
    settings::are_checked(world, &[INFER], false);
}

#[then("Persist constraints is unchecked and disabled")]
fn persistence_is_off(world: &mut BddWorld) {
    settings::are_checked(world, &[PERSIST], false);
    settings::are_enabled(world, &[PERSIST], false);
}

#[when("the user enable Infer constraints")]
fn enable_inference(world: &mut BddWorld) {
    settings::set(world, INFER, true);
}

#[then("Persist constraints becomes available and remains unchecked")]
fn persistence_waits(world: &mut BddWorld) {
    settings::are_enabled(world, &[PERSIST], true);
    settings::are_checked(world, &[PERSIST], false);
}

#[when("the user check Persist constraints and accept")]
fn accept_persistence(world: &mut BddWorld) {
    settings::set(world, PERSIST, true);
    settings::accept(world);
}

#[then("both settings are restored")]
fn both_are_on_again(world: &mut BddWorld) {
    settings::reopen(world, INFERENCE);
    settings::are_checked(world, &[INFER, PERSIST], true);
}

#[given(
    "the user establishes Infer constraints, Persist constraints and all nine inference types as checked"
)]
fn all_are_on_at_first(world: &mut BddWorld) {
    settings::open(world, INFERENCE);
    for label in [INFER, PERSIST] {
        settings::set(world, label, true);
    }
    settings::press(world, "Select All");
    settings::are_checked(world, &TYPES, true);
}

#[given("the user selects Parallel and perpendicular priority")]
fn accept_relative_priority(world: &mut BddWorld) {
    settings::press(world, RELATIVE);
    expect::radio_chosen(world, RELATIVE);
    settings::accept(world);
}

#[when("the user open Constraint Settings to Inference and click Clear All")]
fn open_and_clear(world: &mut BddWorld) {
    settings::reopen(world, INFERENCE);
    settings::press(world, "Clear All");
}

#[then("all nine inference types are unchecked")]
fn no_type_is_on(world: &mut BddWorld) {
    settings::are_checked(world, &TYPES, false);
}

#[when("the user click Select All and clear Infer constraints")]
fn select_all_without_inference(world: &mut BddWorld) {
    settings::press(world, "Select All");
    settings::set(world, INFER, false);
}

#[then("Persist constraints, the checked inference types and bulk-selection buttons are disabled")]
fn dependents_wait(world: &mut BddWorld) {
    settings::are_enabled(world, &[PERSIST], false);
    settings::are_checked(world, &TYPES, true);
    settings::are_enabled(world, &TYPES, false);
    settings::are_enabled(world, &BULK, false);
}

#[then("the priority choices remain available")]
fn priority_is_available(world: &mut BddWorld) {
    settings::are_enabled(world, &[RELATIVE, AXIAL], true);
}

#[when("the user click Cancel and reopen Constraint Settings to Inference")]
fn cancel_and_reopen(world: &mut BddWorld) {
    settings::cancel(world);
    settings::reopen(world, INFERENCE);
}

#[then("Infer constraints, Persist constraints and all nine inference types are checked")]
#[then("Infer constraints and Persist constraints and all nine types are checked")]
fn all_are_on(world: &mut BddWorld) {
    settings::are_checked(world, &[INFER, PERSIST], true);
    settings::are_checked(world, &TYPES, true);
}

#[then("Parallel and perpendicular priority remains selected")]
#[then("Parallel and perpendicular priority is selected")]
fn relative_priority_is_kept(world: &mut BddWorld) {
    settings::are_enabled(world, &[RELATIVE], true);
    expect::radio_chosen(world, RELATIVE);
}
