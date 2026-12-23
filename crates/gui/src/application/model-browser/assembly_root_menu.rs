// SPDX-License-Identifier: GPL-2.0-only
//! Context menu for the assembly document root browser row.
use super::browser_root::file_location_item;
use crate::accessible_controls::AccessibleControls;
use crate::application::workspace_layout::browser_view::{BrowserView, muted_menu_item};
use crate::{GuiCommandState, GuiModelBrowser, GuiShellAction};
use imgui::Ui;

pub(super) fn draw(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    muted_item(ui, "Repeat Simplify");
    muted_menu_item_shortcut(ui, "Select Other...", "Ctrl+A");
    ui.separator();
    file_location_item(ui, state, actions);
    let has_doc_folder = state
        .document
        .map(GuiShellAction::OpenDocumentFolder)
        .is_some_and(|action| action.enabled(state));
    crate::accessibility::record_list_item(ui, "Open File Location", has_doc_folder);
    if crate::accessibility::menu_item_enabled(ui, "Copy File Path", browser.path.is_some()) {
        ui.set_clipboard_text(browser.path.as_deref().unwrap_or_default());
    }
    muted_menu_item_shortcut(ui, "Copy", "Ctrl+C");
    ui.separator();
    muted_menu_item_shortcut(ui, "Create Drawing View", "Alt+C");
    muted_menu_item_shortcut(ui, "Create Presentation", "Alt+P");
    muted_item(ui, "Open Drawing");
    muted_item(ui, "Open Presentation");
    ui.separator();
    muted_item(ui, "Create New Folder");
    muted_item(ui, "Purge Unused");
    ui.separator();
    action_menu_item_shortcut(
        ui,
        state,
        "Measure",
        "M",
        GuiShellAction::Command("Inspect.Measure"),
        actions,
    );
    muted_item(ui, "Create Note");
    ui.separator();
    if crate::accessibility::menu_item(ui, "Expand All Children") {
        view.set_expansion(true);
    }
    if crate::accessibility::menu_item(ui, "Collapse All Children") {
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
    muted_item(ui, "How To");
}

fn muted_item(ui: &Ui, label: &str) {
    muted_menu_item(ui, label);
    crate::accessibility::record_list_item(ui, label, false);
}

fn muted_menu_item_shortcut(ui: &Ui, label: &str, shortcut: &str) {
    let _ = ui
        .menu_row_config(label)
        .shortcut(shortcut)
        .enabled(false)
        .build();
    crate::accessibility::record_list_item(ui, &format!("{label} ({shortcut})"), false);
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
    if crate::accessibility::menu_item_enabled(ui, label, enabled) {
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
    let clicked = ui
        .menu_row_config(label)
        .shortcut(shortcut)
        .enabled(enabled)
        .build();
    crate::accessibility::record_list_item(ui, &format!("{label} ({shortcut})"), enabled);
    if clicked {
        actions.push(action);
    }
}
