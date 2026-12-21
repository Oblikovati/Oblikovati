// SPDX-License-Identifier: GPL-2.0-only
//! Shared cross-area UI and dialog Cucumber steps used by Drawing BDD scenarios (#4301).

use crate::{
    a11y::A11yNode,
    steps::drawing::{
        canvas_coords::dismiss_widget_with_escape,
        helpers::{click_widget_live, wait_for_widget},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the MCAD Software uses an isolated application settings profile")]
fn given_isolated_settings_profile(world: &mut BddWorld) {
    world.require_fresh_profile();
}

/// Return the active non-`"Ready"` status-bar prompt text from `nodes`, if any.
pub(crate) fn active_status_prompt_from_nodes(nodes: &[A11yNode]) -> Option<String> {
    nodes
        .iter()
        .find(|n| n.role == "status bar" && !n.name.is_empty() && n.name != "Ready")
        .map(|n| n.name.clone())
}

/// Return the topmost open dialog/window name or active status prompt to dismiss with `Escape`.
pub(crate) fn escape_dismiss_target_from_nodes(nodes: &[A11yNode]) -> Option<String> {
    if let Some(dialog) = nodes
        .iter()
        .rfind(|n| matches!(n.role.as_str(), "dialog" | "window") && !n.name.is_empty())
    {
        return Some(dialog.name.clone());
    }
    active_status_prompt_from_nodes(nodes)
}

#[when("I press Escape")]
fn when_press_escape(world: &mut BddWorld) {
    let nodes = world.query_widgets().unwrap_or_default();
    if let Some(target) = escape_dismiss_target_from_nodes(&nodes) {
        dismiss_widget_with_escape(world, &target);
        return;
    }
    world.tap_key("Escape").expect("press Escape via OS input");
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
