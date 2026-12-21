// SPDX-License-Identifier: GPL-2.0-only
//! Shared cross-area UI and dialog Cucumber steps used by Drawing BDD scenarios (#4301).

use crate::{
    steps::drawing::{
        canvas_coords::retry_with_state,
        helpers::{click_widget_live, wait_for_widget},
        state_polling::poll_state_until,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::time::Duration;

#[given("the MCAD Software uses an isolated application settings profile")]
fn given_isolated_settings_profile(world: &mut BddWorld) {
    world.require_fresh_profile();
}

fn active_status_prompt(world: &BddWorld) -> Option<String> {
    world
        .query_widgets()
        .ok()?
        .into_iter()
        .find(|n| n.role == "status bar" && !n.name.is_empty() && n.name != "Ready")
        .map(|n| n.name)
}

#[when("I press Escape")]
fn when_press_escape(world: &mut BddWorld) {
    let Some(prompt) = active_status_prompt(world) else {
        world.tap_key("Escape").expect("press Escape via OS input");
        return;
    };
    let wait = Duration::from_millis(1500);
    retry_with_state(
        world,
        4,
        |w| w.tap_key("Escape").expect("press Escape via OS input"),
        |w| poll_state_until(w, wait, |w| w.find_widget(&prompt).is_err(), |ok| *ok),
    );
}

#[when("I click OK")]
fn when_click_ok(world: &mut BddWorld) {
    let _ = click_widget_live(world, "OK");
}

#[when("I cancel the dialog")]
fn when_cancel_dialog(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Cancel");
}

#[then("OK is disabled")]
fn then_ok_is_disabled(world: &mut BddWorld) {
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "OK", false);
}

#[then("it offers OK and Cancel")]
fn then_offers_ok_and_cancel(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "OK");
    let _ = wait_for_widget(world, "Cancel");
}
