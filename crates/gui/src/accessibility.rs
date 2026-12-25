// SPDX-License-Identifier: GPL-2.0-only
//! Semantics, rendered widget bounds, and actions for GUI accessibility (#4301).

use crate::widget_abi::window_draw_clip;
use std::cell::RefCell;

/// Semantic role for a rendered GUI widget exposed to AccessKit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GuiAccessibleRole {
    Button,
    Tab,
    TreeItem,
    Dialog,
    /// A dialog that stops the rest of the window until the user answers it.
    ModalDialog,
    StaticText,
    TextInput,
    CheckBox,
    RadioButton,
    ListItem,
    StatusBar,
    Toolbar,
    /// The window of an open menu; its rows are list items.
    Menu,
}

/// Real rendered widget rectangle captured during [`crate::GuiFrameEngine::frame`].
#[derive(Clone, Debug, PartialEq)]
pub struct GuiAccessibleWidget {
    pub role: GuiAccessibleRole,
    pub label: String,
    /// The part that the user can see; empty for a row that its list has scrolled away.
    pub bounds: [f32; 4],
    pub enabled: bool,
    pub focused: bool,
    pub checked: Option<bool>,
    /// What a field holds or a list shows, such as "8 mm"; the label is only its caption.
    pub value: Option<String>,
}

impl GuiAccessibleWidget {
    /// True when no part of the widget is on the screen, thus nobody can point at it.
    pub fn is_scrolled_away(&self) -> bool {
        is_empty(self.bounds)
    }
}

fn is_empty(bounds: [f32; 4]) -> bool {
    bounds[2] <= bounds[0] || bounds[3] <= bounds[1]
}

thread_local! {
    static FRAME_WIDGETS: RefCell<Option<Vec<GuiAccessibleWidget>>> = const { RefCell::new(None) };
}

thread_local! {
    static HIDDEN_CAPTION: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Names each control without a visible caption until it is dropped.
pub(crate) struct HiddenCaptionName(());

impl Drop for HiddenCaptionName {
    fn drop(&mut self) {
        HIDDEN_CAPTION.with(|slot| slot.borrow_mut().take());
    }
}

/// Tell what a control does that shows only an icon or a check box in a table (#4404).
/// Example: `let _name = name_hidden_caption("Large: Line"); ui.check_row("##large-0", &mut large);`
pub(crate) fn name_hidden_caption(name: &str) -> HiddenCaptionName {
    HIDDEN_CAPTION.with(|slot| *slot.borrow_mut() = Some(name.to_owned()));
    HiddenCaptionName(())
}

/// The visible caption of an ImGui label, or the name that the caller gave to a hidden one.
fn accessible_name(label: &str) -> String {
    let caption = strip_imgui_id(label).trim();
    if !caption.is_empty() {
        return caption.to_owned();
    }
    HIDDEN_CAPTION.with(|slot| slot.borrow().clone().unwrap_or_default())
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

/// Draw without a report, for example controls that only give their size to a layout.
pub(crate) fn without_capture<R>(draw: impl FnOnce() -> R) -> R {
    let kept = FRAME_WIDGETS.with(|slot| slot.borrow_mut().take());
    let result = draw();
    FRAME_WIDGETS.with(|slot| *slot.borrow_mut() = kept);
    result
}

fn record_raw_widget(widget: GuiAccessibleWidget) {
    if widget.label.is_empty() || is_empty(widget.bounds) {
        return;
    }
    keep_widget(widget);
}

/// The rectangle of an item continues below the edge of its list. Without the cut, a hidden row
/// tells a place that belongs to a different widget (#4404).
fn record_visible_part(clip: [f32; 4], mut widget: GuiAccessibleWidget) {
    if widget.label.is_empty() || is_empty(widget.bounds) {
        return;
    }
    let [left, top, right, bottom] = clip;
    let [x0, y0, x1, y1] = widget.bounds;
    widget.bounds = [x0.max(left), y0.max(top), x1.min(right), y1.min(bottom)];
    keep_widget(widget);
}

fn keep_widget(widget: GuiAccessibleWidget) {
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

/// Tell a text of the viewport with its unit, and if it is selected. `selected` is `None` for a
/// text that nobody can select.
pub(crate) fn record_annotation(text: &str, value: &str, bounds: [f32; 4], selected: Option<bool>) {
    record_raw_widget(GuiAccessibleWidget {
        role: GuiAccessibleRole::StaticText,
        label: text.trim().to_owned(),
        bounds,
        enabled: true,
        focused: false,
        checked: selected,
        value: Some(value.to_owned()),
    });
}

/// Append `widget`, or refresh the state of the previous entry when the same item is
/// recorded twice in a row (a draw helper and its caller both record the last item).
/// A row of a tree is drawn as a row of a list, or as a text in the results of a search, thus both
/// reports are for one control. AccessKit keeps only the first of two nodes with one name and one
/// place (#4433).
fn is_same_control(last: &GuiAccessibleWidget, next: &GuiAccessibleWidget) -> bool {
    use GuiAccessibleRole::{ListItem, StaticText, TreeItem};
    let is_tree_row = matches!((last.role, next.role), (ListItem | StaticText, TreeItem));
    (is_tree_row || last.role == next.role)
        && last.label == next.label
        && last.bounds == next.bounds
}

fn push_or_refresh_widget(widgets: &mut Vec<GuiAccessibleWidget>, widget: GuiAccessibleWidget) {
    if let Some(last) = widgets.last_mut()
        && is_same_control(last, &widget)
    {
        last.role = widget.role;
        last.enabled = widget.enabled;
        last.focused = widget.focused;
        last.checked = widget.checked.or(last.checked);
        last.value = widget.value.or(last.value.take());
        return;
    }
    widgets.push(widget);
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

/// The tooltip is a window of its own below the pointer, with no item to read a place from.
pub(crate) fn record_tip(ui: &imgui::Ui, text: &str) {
    let [x, y] = ui.io().mouse_pos;
    let [width, height] = ui.calc_text_size(text);
    let bounds = [x, y, x + width.max(1.), y + height.max(1.)];
    record_widget(GuiAccessibleRole::StaticText, text, bounds, true, false);
}

pub(crate) fn record_tree_item(ui: &imgui::Ui, label: &str, enabled: bool) {
    record_last_item(ui, GuiAccessibleRole::TreeItem, label, enabled);
}

pub(crate) fn record_dialog(ui: &imgui::Ui, title: &str) {
    record_current_window(ui, GuiAccessibleRole::Dialog, title);
}

/// The caption is the same for each menu, because the owner knows only an internal id.
pub(crate) fn record_menu(ui: &imgui::Ui) {
    record_current_window(ui, GuiAccessibleRole::Menu, "Menu");
}

/// Example: `record_modal(ui, "Create Linear Dimension")` in the modal popup.
pub(crate) fn record_modal(ui: &imgui::Ui, title: &str) {
    record_current_window(ui, GuiAccessibleRole::ModalDialog, title);
}

pub(crate) fn record_button(ui: &imgui::Ui, label: &str, enabled: bool) {
    record_last_item(ui, GuiAccessibleRole::Button, label, enabled);
}

/// Tell the caption and the content of the text field that was drawn last.
/// Example: `record_input(ui, "Distance A", "8 mm", true)`.
pub(crate) fn record_input(ui: &imgui::Ui, label: &str, value: &str, enabled: bool) {
    record_last_value(ui, GuiAccessibleRole::TextInput, label, value, enabled);
}

/// Tell the caption and the content of the control that was drawn last.
/// Example: `record_last_value(ui, GuiAccessibleRole::ListItem, "Direction", "Reversed", true)`.
pub(crate) fn record_last_value(
    ui: &imgui::Ui,
    role: GuiAccessibleRole,
    label: &str,
    value: &str,
    enabled: bool,
) {
    let (min, max) = (ui.item_rect_min(), ui.item_rect_max());
    let bounds = [min[0], min[1], max[0], max[1]];
    let shown = ShownValue {
        role,
        label,
        value,
        bounds,
        clip: window_draw_clip(ui),
    };
    record_value(ui, shown, enabled);
}

/// A control with a caption, a content, and a place on the screen.
pub(crate) struct ShownValue<'a> {
    pub role: GuiAccessibleRole,
    pub label: &'a str,
    pub value: &'a str,
    pub bounds: [f32; 4],
    /// The visible area of the window with the control. An open list is a window of its own, and
    /// its area hid the place of the closed field (#4433).
    pub clip: [f32; 4],
}

/// Tell a control whose place is not that of the last item; an open list is an example.
pub(crate) fn record_value(ui: &imgui::Ui, shown: ShownValue<'_>, enabled: bool) {
    let widget = GuiAccessibleWidget {
        role: shown.role,
        label: strip_imgui_id(shown.label).trim().to_owned(),
        bounds: shown.bounds,
        enabled: enabled && !crate::widget_abi::current_item_disabled(ui),
        focused: ui.is_item_focused(),
        checked: None,
        value: Some(shown.value.to_owned()),
    };
    record_visible_part(shown.clip, widget);
}

/// Tell a name and a value of something that is not a widget, between two corners of the window.
/// Example: `record_drawn_value(GuiAccessibleRole::StaticText, "Hull", "bold", [[0., 0.], [40., 9.]])`.
pub(crate) fn record_drawn_value(
    role: GuiAccessibleRole,
    label: &str,
    value: &str,
    [min, max]: [[f32; 2]; 2],
) {
    record_raw_widget(GuiAccessibleWidget {
        role,
        label: strip_imgui_id(label).trim().to_owned(),
        bounds: [min[0], min[1], max[0], max[1]],
        enabled: true,
        focused: false,
        checked: None,
        value: Some(value.to_owned()),
    });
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

pub(crate) fn menu_item_checked(ui: &imgui::Ui, label: &str, checked: bool) -> bool {
    let clicked = ui.menu_item_config(label).selected(checked).build();
    let role = GuiAccessibleRole::ListItem;
    record_last_item_checked(ui, role, label, true, Some(checked));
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
