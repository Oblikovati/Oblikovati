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
    draw_file_and_clipboard_section(ui, state, browser, actions);
    draw_creation_and_folder_section(ui);
    draw_measure_and_expansion_section(ui, state, view, actions);
    action_menu_item(
        ui,
        state,
        "iProperties",
        GuiShellAction::OpenIProperties,
        actions,
    );
    muted_menu_item(ui, "How To");
}

fn draw_file_and_clipboard_section(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    actions: &mut Vec<GuiShellAction>,
) {
    muted_menu_item(ui, "Repeat Simplify");
    muted_menu_item_shortcut(ui, "Select Other...", "Ctrl+A");
    ui.separator();
    file_location_item(ui, state, actions);
    if crate::accessibility::menu_item_enabled(ui, "Copy File Path", browser.path.is_some()) {
        ui.set_clipboard_text(browser.path.as_deref().unwrap_or_default());
    }
    muted_menu_item_shortcut(ui, "Copy", "Ctrl+C");
    ui.separator();
}

fn draw_creation_and_folder_section(ui: &Ui) {
    muted_menu_item_shortcut(ui, "Create Drawing View", "Alt+C");
    muted_menu_item_shortcut(ui, "Create Presentation", "Alt+P");
    muted_menu_item(ui, "Open Drawing");
    muted_menu_item(ui, "Open Presentation");
    ui.separator();
    muted_menu_item(ui, "Create New Folder");
    muted_menu_item(ui, "Purge Unused");
    ui.separator();
}

fn draw_measure_and_expansion_section(
    ui: &Ui,
    state: &GuiCommandState,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let measure = GuiShellAction::Command("Inspect.Measure");
    action_menu_item_shortcut(ui, state, "Measure", "M", measure, actions);
    muted_menu_item(ui, "Create Note");
    ui.separator();
    if crate::accessibility::menu_item(ui, "Expand All Children") {
        view.set_expansion(true);
    }
    if crate::accessibility::menu_item(ui, "Collapse All Children") {
        view.set_expansion(false);
    }
    ui.separator();
}

fn muted_menu_item_shortcut(ui: &Ui, label: &str, shortcut: &str) {
    let _ = ui
        .menu_row_config(label)
        .shortcut(shortcut)
        .enabled(false)
        .build();
    crate::accessibility::record_list_item(ui, &format!("{label} ({shortcut})"), false);
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tip_text("This command is not available in this build.");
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
