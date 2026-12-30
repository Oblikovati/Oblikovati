// SPDX-License-Identifier: GPL-2.0-only
//! Mouse work in the Constraint Settings panel, and checks of its fields (#4430).

use super::{
    dimensions_group::{annotation, round_tool},
    pick,
    shared::click_ui,
    transforms_group::done_button,
};
use crate::{steps::expect, world::BddWorld};
use oblikovati_bdd_core::steps::part::panel_scroll::reveal;

const PANEL: &str = "Constraint Settings";
pub(super) const GENERAL: &str = "General";
pub(super) const INFERENCE: &str = "Inference";
pub(super) const RELAX: &str = "Relax Mode";
pub(super) const INFER: &str = "Infer Constraints";
pub(super) const PERSIST: &str = "Persist Constraints";
/// The two buttons that change all types of a page.
pub(super) const BULK: [&str; 2] = ["Select All", "Clear All"];

fn is_open(world: &BddWorld) -> bool {
    let nodes = world.query_widgets().expect("query widgets");
    nodes
        .iter()
        .any(|node| node.role == "dialog" && node.name == PANEL)
}

/// Show a page of the panel. A closed panel opens from the menu of the sketch.
///
/// # Example
/// `constraint_settings::open(world, constraint_settings::INFERENCE)`
pub(super) fn open(world: &mut BddWorld, page: &str) {
    if !is_open(world) {
        round_tool::leave(world);
        pick::right_click(world, pick::Target::Empty);
        annotation::choose_row(world, "Constraint Settings...");
        expect::panel_open(world, &[PANEL], true);
    }
    click_ui(world, page);
}

/// Use the settings, and close the panel. Without a change the same button has the name Close.
///
/// # Example
/// `constraint_settings::accept(world)`
pub(super) fn accept(world: &mut BddWorld) {
    let is_changed = world.find_widget("OK").is_ok();
    close(world, if is_changed { "OK" } else { "Close" });
}

/// Drop the edits, and close the panel.
///
/// # Example
/// `constraint_settings::cancel(world)`
pub(super) fn cancel(world: &mut BddWorld) {
    close(world, "Cancel");
}

fn close(world: &mut BddWorld, button: &str) {
    done_button::close_with(world, PANEL, button);
    expect::panel_open(world, &[PANEL], false);
}

/// Open the panel again after a step closed it.
///
/// # Example
/// `constraint_settings::reopen(world, constraint_settings::RELAX)`
pub(super) fn reopen(world: &mut BddWorld, page: &str) {
    expect::panel_open(world, &[PANEL], false);
    open(world, page);
}

/// Click a check box of the page in front, if it does not have this state.
///
/// # Example
/// `constraint_settings::set(world, constraint_settings::INFER, false)`
pub(super) fn set(world: &mut BddWorld, label: &str, is_on: bool) {
    reveal(world, label);
    let field = world.find_widget(label);
    let field = field.unwrap_or_else(|cause| panic!("check box {label:?}: {cause}"));
    if field.checked != is_on {
        click_ui(world, label);
    }
    expect::widget_checked(world, &[label], is_on);
}

/// Each check box has this state.
///
/// # Example
/// `constraint_settings::are_checked(world, &["Tangent"], true)`
pub(super) fn are_checked(world: &mut BddWorld, labels: &[&str], is_on: bool) {
    for label in labels {
        reveal(world, label);
        expect::widget_checked(world, &[label], is_on);
    }
}

/// The user can change each field, or can only see it.
///
/// # Example
/// `constraint_settings::are_enabled(world, &constraint_settings::BULK, false)`
pub(super) fn are_enabled(world: &mut BddWorld, labels: &[&str], is_on: bool) {
    for label in labels {
        reveal(world, label);
        expect::widget_enabled(world, &[label], is_on);
    }
}

/// Click a button of the page in front.
///
/// # Example
/// `constraint_settings::press(world, "Clear All")`
pub(super) fn press(world: &mut BddWorld, button: &str) {
    reveal(world, button);
    click_ui(world, button);
}
