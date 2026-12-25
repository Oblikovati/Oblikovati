// SPDX-License-Identifier: GPL-2.0-only
//! Shared cross-area UI and dialog Cucumber steps used by Drawing BDD scenarios (#4301).

use crate::{
    a11y::A11yNode,
    steps::drawing::{
        canvas_coords::{EscapeDismissTarget, try_dismiss_node_with_escape},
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

fn is_modal_window(node: &A11yNode) -> bool {
    let name = node.name.trim();
    if name.is_empty() {
        return false;
    }
    node.role == "dialog" || (node.role == "frame" && !name.contains("Oblikovati"))
}

fn is_dockable_property_panel(dialog_slice: &[A11yNode]) -> bool {
    dialog_slice
        .iter()
        .any(|n| n.role == "button" && n.name.trim() == "Apply")
}

fn has_trailing_popup_menu(slice: &[A11yNode]) -> bool {
    let Some(last_item) = slice.iter().rposition(|n| n.role == "list item") else {
        return false;
    };
    !slice[last_item + 1..].iter().any(|n| n.role == "button")
}

fn topmost_dismissible_modal(nodes: &[A11yNode]) -> Option<(usize, &A11yNode)> {
    let mut next_modal = nodes.len();
    for (idx, node) in nodes.iter().enumerate().rev() {
        if !is_modal_window(node) {
            continue;
        }
        let own_slice = &nodes[idx + 1..next_modal];
        next_modal = idx;
        if !is_dockable_property_panel(own_slice) {
            return Some((idx, node));
        }
    }
    None
}

/// Return the topmost dismissible modal (`dialog`/secondary `frame`) or active status prompt
/// to dismiss with `Escape`, ignoring non-closing dockable property panels and returning `None`
/// while a trailing popup menu (`list item`) is open above controls (#4301).
pub(crate) fn escape_dismiss_target_from_nodes(nodes: &[A11yNode]) -> Option<EscapeDismissTarget> {
    if let Some((idx, dialog)) = topmost_dismissible_modal(nodes) {
        if has_trailing_popup_menu(&nodes[idx + 1..]) {
            return None;
        }
        return Some(EscapeDismissTarget {
            role: dialog.role.clone(),
            name: dialog.name.clone(),
        });
    }
    if has_trailing_popup_menu(nodes) {
        return None;
    }
    active_status_prompt_from_nodes(nodes).map(|name| EscapeDismissTarget {
        role: "status bar".to_owned(),
        name,
    })
}

#[when("I press Escape")]
fn when_press_escape(world: &mut BddWorld) {
    let nodes = world.query_widgets().unwrap_or_default();
    if let Some(target) = escape_dismiss_target_from_nodes(&nodes) {
        try_dismiss_node_with_escape(world, &target.role, &target.name);
        return;
    }
    world.tap_key("Escape").expect("press Escape via OS input");
}

#[when("I click OK")]
fn when_click_ok(world: &mut BddWorld) {
    super::helpers::click_dialog_button_live(world, "OK");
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
