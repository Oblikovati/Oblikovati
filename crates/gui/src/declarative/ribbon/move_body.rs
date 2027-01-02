// SPDX-License-Identifier: GPL-2.0-only
//! Move Bodies uses the same action in both ribbon locations and the toolbar (#4098).
use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
const MAIN: &str = "part.model.modify.move-bodies-main";
const MAIN_MENU: &str = "##move-body-main-context";
pub(crate) const LABEL: &str = "Move Bodies";

pub(crate) fn is_main(
    customization: &crate::application::ribbon_customization::RibbonCustomization,
) -> bool {
    customization.builtin_expanded(MAIN)
}
pub(crate) fn set_main(
    customization: &mut crate::application::ribbon_customization::RibbonCustomization,
    main: bool,
) -> Result<(), String> {
    customization.relocate_builtin(MAIN, main)
}
/// The button in the main panel with its shortcut menu.
/// Example: `move_body::main_button(ui, size, state, actions, owners)`.
pub(crate) fn main_button(
    ui: &Ui,
    size: [f32; 2],
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
) {
    let action = GuiShellAction::OpenMoveBody;
    let icons = owners.icons;
    icons.command_button(ui, LABEL, action, state, size, actions);
    let hovered = ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED);
    if hovered && ui.is_mouse_clicked(imgui::MouseButton::Right) {
        owners.quick_access.command_took_right_click = true;
    }
    let opened = hovered && ui.is_mouse_released(imgui::MouseButton::Right);
    if opened {
        ui.open_popup(MAIN_MENU);
    }
    main_menu(ui, state, owners, opened);
}

fn main_menu(
    ui: &Ui,
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    opened: bool,
) {
    let Some(_menu) = ui.popup_menu(MAIN_MENU) else {
        return;
    };
    if opened {
        ui.set_keyboard_focus_here();
    }
    if menu_item(ui, "Move to Expanded Panel", true)
        && let Err(error) = set_main(owners.customization, false)
    {
        owners.customization.report_command_error(error);
    }
    add_to_toolbar_item(ui, state, owners.quick_access);
}

fn add_to_toolbar_item(
    ui: &Ui,
    state: &GuiCommandState,
    toolbar: &mut crate::application::quick_access_toolbar::QuickAccessToolbar,
) {
    let is_new = !toolbar.has_ribbon_command(state, LABEL);
    if menu_item(ui, "Add to Quick Access Toolbar", is_new) {
        toolbar.add_ribbon_command(state, LABEL);
    }
}

/// Activate a context-menu row with pointer or focused Enter; example: `menu_item(ui, "Move", true)`.
pub(crate) fn menu_item(ui: &Ui, label: &str, enabled: bool) -> bool {
    let clicked = ui.menu_row_config(label).enabled(enabled).build();
    let keyboard = enabled
        && ui.is_item_focused()
        && (ui.is_key_pressed_no_repeat(imgui::Key::Enter)
            || ui.is_key_pressed_no_repeat(imgui::Key::KeypadEnter));
    if keyboard {
        ui.close_current_popup();
    }
    clicked || keyboard
}
