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

/// A caption and its text field; true when the user changed the text.
pub(super) fn input(ui: &Ui, caption: &str, text: &mut String, enabled: bool) -> bool {
    let _disabled = ui.begin_disabled(!enabled);
    ui.plain_text(caption);
    ui.same_line_with_pos(130.);
    ui.set_next_item_width(-1.);
    let changed = ui.input_text(format!("##row-{caption}"), text).build();
    record_input(ui, caption, text, enabled);
    changed
}
