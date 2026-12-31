// SPDX-License-Identifier: GPL-2.0-only
//! What a control tells to a screen reader more than its place: the name of a control without a
//! caption, its content, and the part of it that the user can see (#4404, #4433).

use super::accessible_capture::keep_widget;
use super::accessible_widget::{GuiAccessibleRole, GuiAccessibleWidget, is_empty};
use crate::accessibility::{
    record_current_window, record_last_item_checked, record_raw_widget, record_widget,
    strip_imgui_id,
};
use crate::widget_abi::window_draw_clip;
use std::cell::RefCell;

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
pub(crate) fn accessible_name(label: &str) -> String {
    let caption = strip_imgui_id(label).trim();
    if !caption.is_empty() {
        return caption.to_owned();
    }
    HIDDEN_CAPTION.with(|slot| slot.borrow().clone().unwrap_or_default())
}

/// The rectangle of an item continues below the edge of its list. Without the cut, a hidden row
/// tells a place that belongs to a different widget (#4404).
pub(crate) fn record_visible_part(clip: [f32; 4], mut widget: GuiAccessibleWidget) {
    if widget.label.is_empty() || is_empty(widget.bounds) {
        return;
    }
    let [left, top, right, bottom] = clip;
    let [x0, y0, x1, y1] = widget.bounds;
    widget.bounds = [x0.max(left), y0.max(top), x1.min(right), y1.min(bottom)];
    keep_widget(widget);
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

/// A row of a tree is drawn as a row of a list, or as a text in the results of a search, thus both
/// reports are for one control. AccessKit keeps only the first of two nodes with one name and one
/// place (#4433).
pub(crate) fn is_same_control(last: &GuiAccessibleWidget, next: &GuiAccessibleWidget) -> bool {
    use GuiAccessibleRole::{ListItem, StaticText, TreeItem};
    let is_tree_row = matches!((last.role, next.role), (ListItem | StaticText, TreeItem));
    (is_tree_row || last.role == next.role)
        && last.label == next.label
        && last.bounds == next.bounds
}

/// The tooltip is a window of its own below the pointer, with no item to read a place from.
pub(crate) fn record_tip(ui: &imgui::Ui, text: &str) {
    let [x, y] = ui.io().mouse_pos;
    let [width, height] = ui.calc_text_size(text);
    let bounds = [x, y, x + width.max(1.), y + height.max(1.)];
    record_widget(GuiAccessibleRole::StaticText, text, bounds, true, false);
}

/// The caption is the same for each menu, because the owner knows only an internal id.
pub(crate) fn record_menu(ui: &imgui::Ui) {
    record_current_window(ui, GuiAccessibleRole::Menu, "Menu");
}

/// Example: `record_modal(ui, "Create Linear Dimension")` in the modal popup.
pub(crate) fn record_modal(ui: &imgui::Ui, title: &str) {
    record_current_window(ui, GuiAccessibleRole::ModalDialog, title);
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

/// Draw `shown` as a secondary text, and tell the caption and the complete content instead of it. A
/// text with only its own words has the same name as the object that it is about (#4405).
/// Example: `draw_value_text(ui, "Picks of Faces", "Patch1, Patch2", "Patch1, ...")`.
pub(crate) fn draw_value_text(ui: &imgui::Ui, label: &str, value: &str, shown: &str) {
    ui.text_disabled(shown);
    record_last_value(ui, GuiAccessibleRole::StaticText, label, value, true);
}

/// Tell the caption and the content of the text field that was drawn last.
/// Example: `record_input(ui, "Distance A", "8 mm", true)`.
pub(crate) fn record_input(ui: &imgui::Ui, label: &str, value: &str, enabled: bool) {
    record_last_value(ui, GuiAccessibleRole::TextInput, label, value, enabled);
}

/// Tell a text field with a box of `width` pixels, without the label after it. A click on the label
/// does not start the text, and with a long label the middle of both is not in the box (#4405).
/// Example: `record_input_box(ui, "Smoothing Passes", ("3", 64.0), true)`.
pub(crate) fn record_input_box(
    ui: &imgui::Ui,
    label: &str,
    (value, width): (&str, f32),
    enabled: bool,
) {
    let ([left, top], [_, bottom]) = (ui.item_rect_min(), ui.item_rect_max());
    let shown = ShownValue {
        role: GuiAccessibleRole::TextInput,
        label,
        value,
        bounds: [left, top, left + width, bottom],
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
    record_value_checked(ui, shown, enabled, None);
}

/// Tell a control with an explicit checked/expanded state and custom bounds.
pub(crate) fn record_value_checked(
    ui: &imgui::Ui,
    shown: ShownValue<'_>,
    enabled: bool,
    checked: Option<bool>,
) {
    let widget = GuiAccessibleWidget {
        role: shown.role,
        label: strip_imgui_id(shown.label).trim().to_owned(),
        bounds: shown.bounds,
        enabled: enabled && !crate::widget_abi::current_item_disabled(ui),
        focused: ui.is_item_focused(),
        checked,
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

pub(crate) fn menu_item_checked(ui: &imgui::Ui, label: &str, checked: bool) -> bool {
    let clicked = ui.menu_item_config(label).selected(checked).build();
    let role = GuiAccessibleRole::ListItem;
    record_last_item_checked(ui, role, label, true, Some(checked));
    clicked
}
