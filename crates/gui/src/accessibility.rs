// SPDX-License-Identifier: GPL-2.0-only
//! Semantics, rendered widget bounds, and actions for GUI accessibility (#4301).

use std::cell::RefCell;

/// Semantic role for a rendered GUI widget exposed to AccessKit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GuiAccessibleRole {
    Button,
    Tab,
    TreeItem,
    Dialog,
    StaticText,
    TextInput,
    CheckBox,
    RadioButton,
    ListItem,
    StatusBar,
    Toolbar,
}

/// Real rendered widget rectangle captured during [`crate::GuiFrameEngine::frame`].
#[derive(Clone, Debug, PartialEq)]
pub struct GuiAccessibleWidget {
    pub role: GuiAccessibleRole,
    pub label: String,
    pub bounds: [f32; 4],
    pub enabled: bool,
    pub focused: bool,
    pub checked: Option<bool>,
}

thread_local! {
    static FRAME_WIDGETS: RefCell<Option<Vec<GuiAccessibleWidget>>> = const { RefCell::new(None) };
}

/// Frame-scoped RAII guard capturing rendered ImGui widget bounds for one frame.
pub(crate) struct AccessibleCaptureGuard {
    active: bool,
}

impl Drop for AccessibleCaptureGuard {
    fn drop(&mut self) {
        if self.active {
            FRAME_WIDGETS.with(|slot| {
                *slot.borrow_mut() = None;
            });
        }
    }
}

pub(crate) fn begin_frame_capture() -> AccessibleCaptureGuard {
    FRAME_WIDGETS.with(|slot| {
        *slot.borrow_mut() = Some(Vec::with_capacity(64));
    });
    AccessibleCaptureGuard { active: true }
}

pub(crate) fn finish_frame_capture(
    mut guard: AccessibleCaptureGuard,
    scale: [f32; 2],
) -> Vec<GuiAccessibleWidget> {
    guard.active = false;
    let mut widgets = FRAME_WIDGETS
        .with(|slot| slot.borrow_mut().take())
        .unwrap_or_default();
    for widget in &mut widgets {
        scale_bounds(&mut widget.bounds, scale);
    }
    widgets
}

fn record_raw_widget(
    role: GuiAccessibleRole,
    label: &str,
    bounds: [f32; 4],
    enabled: bool,
    focused: bool,
    checked: Option<bool>,
) {
    let clean = label.trim();
    if clean.is_empty() || bounds[2] <= bounds[0] || bounds[3] <= bounds[1] {
        return;
    }
    let widget = GuiAccessibleWidget {
        role,
        label: clean.to_owned(),
        bounds,
        enabled,
        focused,
        checked,
    };
    FRAME_WIDGETS.with(|slot| {
        if let Some(widgets) = slot.borrow_mut().as_mut() {
            push_or_refresh_widget(widgets, widget);
        }
    });
}

pub(crate) fn record_widget_with_checked(
    role: GuiAccessibleRole,
    label: &str,
    bounds: [f32; 4],
    enabled: bool,
    focused: bool,
    checked: Option<bool>,
) {
    record_raw_widget(
        role,
        strip_imgui_id(label),
        bounds,
        enabled,
        focused,
        checked,
    );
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

/// Append `widget`, or refresh the state of the previous entry when the same item is
/// recorded twice in a row (a draw helper and its caller both record the last item).
fn push_or_refresh_widget(widgets: &mut Vec<GuiAccessibleWidget>, widget: GuiAccessibleWidget) {
    if let Some(last) = widgets.last_mut()
        && last.role == widget.role
        && last.label == widget.label
        && last.bounds == widget.bounds
    {
        last.enabled = widget.enabled;
        last.focused = widget.focused;
        last.checked = widget.checked.or(last.checked);
        return;
    }
    widgets.push(widget);
}

/// Record free text painted on a draw list (sheet annotations, dimension values) as a static
/// text label with its rendered rectangle `min` .. `min + size`, preserving `"##"` verbatim.
pub(crate) fn record_drawn_text(text: &str, min: [f32; 2], size: [f32; 2]) {
    record_raw_widget(
        GuiAccessibleRole::StaticText,
        text,
        [min[0], min[1], min[0] + size[0], min[1] + size[1]],
        true,
        false,
        None,
    );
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
    let effective_enabled = enabled && !crate::widget_abi::current_item_disabled(ui);
    record_widget_with_checked(
        role,
        label,
        [min[0], min[1], max[0], max[1]],
        effective_enabled,
        ui.is_item_focused(),
        checked,
    );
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

pub(crate) fn record_input(ui: &imgui::Ui, label: &str, enabled: bool) {
    record_last_item(ui, GuiAccessibleRole::TextInput, label, enabled);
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

pub(crate) fn menu_item_selected(ui: &imgui::Ui, label: &str, selected: bool) -> bool {
    let clicked = ui.menu_item_config(label).selected(selected).build();
    record_last_item_checked(
        ui,
        GuiAccessibleRole::CheckBox,
        label,
        true,
        Some(selected || clicked),
    );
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

pub(crate) fn button(ui: &imgui::Ui, label: &str, size: [f32; 2], enabled: bool) -> bool {
    let clicked = crate::widget_abi::button(ui, label, size);
    record_button(ui, label, enabled);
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

pub(crate) fn radio_button<T: Copy + PartialEq>(
    ui: &imgui::Ui,
    label: &str,
    value: &mut T,
    target: T,
    enabled: bool,
) -> bool {
    let changed = ui.radio_button(label, value, target);
    record_last_item_checked(
        ui,
        GuiAccessibleRole::CheckBox,
        label,
        enabled,
        Some(*value == target),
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

pub(crate) fn combo_simple_string<T: AsRef<str>>(
    ui: &imgui::Ui,
    label: &str,
    current_item: &mut usize,
    items: &[T],
    enabled: bool,
) -> bool {
    let changed = ui.combo_simple_string(label, current_item, items);
    record_list_item(ui, label, enabled);
    changed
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

fn strip_imgui_id(label: &str) -> &str {
    label.split("##").next().unwrap_or(label)
}

fn scale_bounds(bounds: &mut [f32; 4], scale: [f32; 2]) {
    bounds[0] *= scale[0];
    bounds[1] *= scale[1];
    bounds[2] *= scale[0];
    bounds[3] *= scale[1];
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
