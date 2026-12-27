// SPDX-License-Identifier: GPL-2.0-only
//! Semantics, rendered widget bounds, and actions for GUI accessibility (#4301).

pub(crate) use crate::declarative::accessible_capture::{
    AccessibleCaptureGuard, begin_frame_capture, finish_frame_capture, keep_widget, without_capture,
};
pub(crate) use crate::declarative::accessible_values::record_input;
use crate::declarative::accessible_values::{accessible_name, record_visible_part};
pub(crate) use crate::declarative::accessible_widget::is_empty;
pub use crate::declarative::accessible_widget::{GuiAccessibleRole, GuiAccessibleWidget};
use crate::widget_abi::window_draw_clip;

pub(crate) fn record_raw_widget(widget: GuiAccessibleWidget) {
    if widget.label.is_empty() || is_empty(widget.bounds) {
        return;
    }
    keep_widget(widget);
}

pub(crate) fn record_widget_with_checked(
    role: GuiAccessibleRole,
    label: &str,
    bounds: [f32; 4],
    enabled: bool,
    focused: bool,
    checked: Option<bool>,
) {
    record_raw_widget(GuiAccessibleWidget {
        role,
        label: strip_imgui_id(label).trim().to_owned(),
        bounds,
        enabled,
        focused,
        checked,
        value: None,
    });
}

pub(crate) fn record_widget(
    role: GuiAccessibleRole,
    label: &str,
    bounds: [f32; 4],
    enabled: bool,
    focused: bool,
) {
    record_widget_with_checked(role, label, bounds, enabled, focused, None);
}

pub(crate) fn record_last_item(
    ui: &imgui::Ui,
    role: GuiAccessibleRole,
    label: &str,
    enabled: bool,
) {
    record_last_item_checked(ui, role, label, enabled, None);
}

pub(crate) fn record_last_item_checked(
    ui: &imgui::Ui,
    role: GuiAccessibleRole,
    label: &str,
    enabled: bool,
    checked: Option<bool>,
) {
    let min = ui.item_rect_min();
    let max = ui.item_rect_max();
    let widget = GuiAccessibleWidget {
        role,
        label: accessible_name(label),
        bounds: [min[0], min[1], max[0], max[1]],
        enabled: enabled && !crate::widget_abi::current_item_disabled(ui),
        focused: ui.is_item_focused(),
        checked,
        value: None,
    };
    record_visible_part(window_draw_clip(ui), widget);
}

pub(crate) fn record_tree_item(ui: &imgui::Ui, label: &str, enabled: bool) {
    record_last_item(ui, GuiAccessibleRole::TreeItem, label, enabled);
}

pub(crate) fn record_dialog(ui: &imgui::Ui, title: &str) {
    record_current_window(ui, GuiAccessibleRole::Dialog, title);
}

pub(crate) fn record_button(ui: &imgui::Ui, label: &str, enabled: bool) {
    record_last_item(ui, GuiAccessibleRole::Button, label, enabled);
}

pub(crate) fn record_list_item(ui: &imgui::Ui, label: &str, enabled: bool) {
    record_last_item(ui, GuiAccessibleRole::ListItem, label, enabled);
}

pub(crate) fn menu_item(ui: &imgui::Ui, label: &str) -> bool {
    let clicked = ui.menu_item(label);
    record_last_item(ui, GuiAccessibleRole::ListItem, label, true);
    clicked
}

pub(crate) fn menu_item_enabled(ui: &imgui::Ui, label: &str, enabled: bool) -> bool {
    let clicked = ui.menu_item_config(label).enabled(enabled).build();
    record_last_item(ui, GuiAccessibleRole::ListItem, label, enabled);
    clicked
}

pub(crate) fn menu_item_shortcut(
    ui: &imgui::Ui,
    label: &str,
    shortcut: &str,
    enabled: bool,
) -> bool {
    let clicked = ui
        .menu_item_config(label)
        .shortcut(shortcut)
        .enabled(enabled)
        .build();
    record_last_item(ui, GuiAccessibleRole::ListItem, label, enabled);
    clicked
}

pub(crate) fn checkbox(ui: &imgui::Ui, label: &str, value: &mut bool, enabled: bool) -> bool {
    let changed = ui.checkbox(label, value);
    record_last_item_checked(
        ui,
        GuiAccessibleRole::CheckBox,
        label,
        enabled,
        Some(*value),
    );
    changed
}

pub(crate) fn radio_button_bool(ui: &imgui::Ui, label: &str, active: bool, enabled: bool) -> bool {
    let clicked = ui.radio_button_bool(label, active);
    record_last_item_checked(
        ui,
        GuiAccessibleRole::CheckBox,
        label,
        enabled,
        Some(active || clicked),
    );
    clicked
}

pub(crate) fn record_current_window(ui: &imgui::Ui, role: GuiAccessibleRole, label: &str) {
    let pos = ui.window_pos();
    let size = ui.window_size();
    record_widget(
        role,
        label,
        [pos[0], pos[1], pos[0] + size[0], pos[1] + size[1]],
        true,
        ui.is_window_focused(),
    );
}

pub(crate) fn strip_imgui_id(label: &str) -> &str {
    label.split("##").next().unwrap_or(label)
}

/// A choice in the active guarded-close prompt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiClosePromptChoice {
    ContinueSketch,
    Save,
    Discard,
    Cancel,
}

/// One visible prompt button and its framebuffer bounds.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiClosePromptButton {
    pub label: &'static str,
    pub choice: GuiClosePromptChoice,
    pub bounds: [f32; 4],
    pub focused: bool,
}

/// The current guarded-close prompt as drawn by the GUI.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiClosePrompt {
    pub title: &'static str,
    pub message: String,
    pub bounds: [f32; 4],
    pub buttons: Vec<GuiClosePromptButton>,
}

/// A visible application-frame or close-prompt control that can receive keyboard focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiAccessibleFocus {
    Frame(usize),
    ClosePrompt(GuiClosePromptChoice),
}

pub(crate) fn focused_activation(ui: &imgui::Ui) -> bool {
    let io = ui.io();
    ui.is_item_focused()
        && !io.key_ctrl
        && !io.key_alt
        && !io.key_super
        && (ui.is_key_pressed_no_repeat(imgui::Key::Enter)
            || ui.is_key_pressed_no_repeat(imgui::Key::Space))
}

#[cfg(test)]
#[path = "accessibility_tests.rs"]
mod tests;
