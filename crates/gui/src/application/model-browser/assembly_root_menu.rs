// SPDX-License-Identifier: GPL-2.0-only
//! Context menu for the assembly document root browser row.
use super::browser_root::file_location_item;
use crate::application::workspace_layout::browser_view::{BrowserView, muted_menu_item};
use crate::{GuiCommandState, GuiInspectAction, GuiModelBrowser, GuiShellAction};
use imgui::Ui;

pub(super) fn draw(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    muted_menu_item(ui, "Repeat Simplify");
    muted_menu_item_shortcut(ui, "Select Other...", "Ctrl+A");
    ui.separator();
    file_location_item(ui, state, actions);
    if ui
        .menu_item_config("Copy File Path")
        .enabled(browser.path.is_some())
        .build()
    {
        ui.set_clipboard_text(browser.path.as_deref().unwrap_or_default());
    }
    muted_menu_item_shortcut(ui, "Copy", "Ctrl+C");
    ui.separator();
    muted_menu_item_shortcut(ui, "Create Drawing View", "Alt+C");
    muted_menu_item_shortcut(ui, "Create Presentation", "Alt+P");
    muted_menu_item(ui, "Open Drawing");
    muted_menu_item(ui, "Open Presentation");
    ui.separator();
    muted_menu_item(ui, "Create New Folder");
    muted_menu_item(ui, "Purge Unused");
    ui.separator();
    action_menu_item_shortcut(
        ui,
        state,
        "Measure",
        "M",
        GuiShellAction::Inspect(GuiInspectAction::StartMeasure),
        actions,
    );
    muted_menu_item(ui, "Create Note");
    ui.separator();
    if ui.menu_item("Expand All Children") {
        view.set_expansion(true);
    }
    if ui.menu_item("Collapse All Children") {
        view.set_expansion(false);
    }
    ui.separator();
    action_menu_item(
        ui,
        state,
        "iProperties",
        GuiShellAction::OpenIProperties,
        actions,
    );
    muted_menu_item(ui, "How To");
}

fn muted_menu_item_shortcut(ui: &Ui, label: &str, shortcut: &str) {
    ui.menu_item_config(label)
        .shortcut(shortcut)
        .enabled(false)
        .build();
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip_text("This command is not available in this build.");
    }
}

fn action_menu_item(
    ui: &Ui,
    state: &GuiCommandState,
    label: &str,
    action: GuiShellAction,
    actions: &mut Vec<GuiShellAction>,
) {
    let enabled = action.enabled(state);
    if ui.menu_item_config(label).enabled(enabled).build() {
        actions.push(action);
    }
}

fn action_menu_item_shortcut(
    ui: &Ui,
    state: &GuiCommandState,
    label: &str,
    shortcut: &str,
    action: GuiShellAction,
    actions: &mut Vec<GuiShellAction>,
) {
    let enabled = action.enabled(state);
    if ui
        .menu_item_config(label)
        .shortcut(shortcut)
        .enabled(enabled)
        .build()
    {
        actions.push(action);
    }
}
