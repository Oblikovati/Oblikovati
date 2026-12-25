// SPDX-License-Identifier: GPL-2.0-only
//! Controls that more than one operation window has.

use crate::accessibility::{GuiAccessibleRole, record_input, record_last_item_checked};
use crate::accessible_controls::AccessibleControls;
use crate::widget_abi;
use imgui::{StyleColor, Ui};

pub(super) fn button(ui: &Ui, label: &str, enabled: bool) -> bool {
    let _disabled = ui.begin_disabled(!enabled);
    widget_abi::button(ui, label, [0.; 2])
}

/// A button that stays lit while its choice is active.
pub(super) fn toggle(ui: &Ui, label: &str, active: bool, enabled: bool) -> bool {
    let _disabled = ui.begin_disabled(!enabled);
    let lit = ui.style_color(StyleColor::ButtonActive);
    let color = active.then(|| ui.push_style_color(StyleColor::Button, lit));
    let pressed = widget_abi::button(ui, label, [0.; 2]);
    drop(color);
    record_last_item_checked(ui, GuiAccessibleRole::Button, label, enabled, Some(active));
    pressed
}

/// The place of a control beside its caption.
pub(super) const FIELD: f32 = 130.;

/// A radio button that can be off.
pub(super) fn radio(ui: &Ui, label: &str, active: bool, enabled: bool) -> bool {
    let _disabled = ui.begin_disabled(!enabled);
    ui.radio_row(label, active)
}

pub(super) fn check(ui: &Ui, label: &str, value: &mut bool, enabled: bool) {
    let _disabled = ui.begin_disabled(!enabled);
    ui.check_row(label, value);
}

/// The caption of the next control, which starts at `field` and goes to the edge of the window.
pub(super) fn caption_at(ui: &Ui, field: f32, caption: &str) {
    ui.align_text_to_frame_padding();
    ui.plain_text(caption);
    ui.same_line_with_pos(field);
    ui.set_next_item_width(-1.);
}

/// A caption and its closed list; true when the user chose a different row.
pub(super) fn pick(ui: &Ui, caption: &str, chosen: &mut usize, rows: &[impl AsRef<str>]) -> bool {
    pick_at(ui, FIELD, caption, chosen, rows, true)
}

/// [`pick`] with its own place for the list, and a list that can be off.
pub(super) fn pick_at(
    ui: &Ui,
    field: f32,
    caption: &str,
    chosen: &mut usize,
    rows: &[impl AsRef<str>],
    enabled: bool,
) -> bool {
    let _disabled = ui.begin_disabled(!enabled);
    caption_at(ui, field, caption);
    let shown = rows.get(*chosen).map_or("", AsRef::as_ref);
    let list = ui.drop_list(format!("##pick-{caption}"), shown);
    list.name(caption).enabled(enabled).choose(chosen, rows)
}

/// A caption and its text field; true when the user changed the text.
pub(super) fn input(ui: &Ui, caption: &str, text: &mut String, enabled: bool) -> bool {
    input_at(ui, FIELD, caption, text, enabled)
}

/// [`input`] with its own place for the field.
pub(super) fn input_at(
    ui: &Ui,
    field: f32,
    caption: &str,
    text: &mut String,
    enabled: bool,
) -> bool {
    let _disabled = ui.begin_disabled(!enabled);
    caption_at(ui, field, caption);
    let changed = ui.input_text(format!("##row-{caption}"), text).build();
    record_input(ui, caption, text, enabled);
    changed
}
