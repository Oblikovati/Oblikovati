// SPDX-License-Identifier: GPL-2.0-only
//! Shared cross-area UI and dialog Cucumber steps used by Drawing BDD scenarios (#4301).

use crate::{
    steps::drawing::helpers::{click_widget_live, wait_for_widget},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the MCAD Software uses an isolated application settings profile")]
fn given_isolated_settings_profile(_world: &mut BddWorld) {
    // AppProcess::spawn always provisions a fresh per-scenario TempDir config profile.
}

#[when("I press Escape")]
fn when_press_escape(world: &mut BddWorld) {
    world.tap_key("Escape").expect("press Escape via OS input");
    world.drawing.active_dialog = None;
}

#[when("I click OK")]
fn when_click_ok(world: &mut BddWorld) {
    let _ = click_widget_live(world, "OK");
    world.drawing.active_dialog = None;
}

#[when("I cancel the dialog")]
fn when_cancel_dialog(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Cancel");
    world.drawing.active_dialog = None;
}

#[then("OK is disabled")]
fn then_ok_is_disabled(world: &mut BddWorld) {
    let ok = wait_for_widget(world, "OK");
    assert!(
        !ok.enabled,
        "expected live OK button to be disabled, got enabled={}",
        ok.enabled
    );
}

#[then("it offers OK and Cancel")]
fn then_offers_ok_and_cancel(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "OK");
    let _ = wait_for_widget(world, "Cancel");
}
