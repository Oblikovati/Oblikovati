// SPDX-License-Identifier: GPL-2.0-only
//! Context help for the direct ribbon panel selector.
use crate::accessible_controls::AccessibleControls;
use imgui::{Key, Ui};

const HELP: &str = "Ribbon Panel Help";
const ARROW: &str = "The down arrow displays more ribbon panels.";
const SHOW: &str = "Select a checkbox to show its panel.";
const HIDE: &str = "Clear a checkbox to hide its panel.";

pub(super) fn draw(ui: &Ui, show_hint: bool) {
    if show_hint && !crate::widget_abi::any_popup_open(ui) {
        draw_hint(ui);
    }
    let Some(_popup) = ui
        .modal_popup_config(HELP)
        .always_auto_resize(true)
        .begin_popup()
    else {
        return;
    };
    draw_help_body(ui);
}

fn draw_hint(ui: &Ui) {
    if ui.is_key_pressed_no_repeat(Key::F1) {
        return ui.open_popup(HELP);
    }
    ui.tooltip(|| {
        ui.plain_text("Show Panels");
        ui.separator();
        ui.plain_text(ARROW);
        crate::accessibility::record_dialog(ui, HELP);
        ui.plain_text(SHOW);
        ui.plain_text(HIDE);
        ui.spacing();
        ui.plain_text("Press F1 for more help.");
    });
}

fn draw_help_body(ui: &Ui) {
    ui.plain_text(SHOW);
    ui.plain_text(HIDE);
    ui.spacing();
    ui.plain_text("Arrow keys move between panels.");
    ui.plain_text("Space changes the focused checkbox.");
    ui.plain_text("Escape closes the panel list and keeps your choices.");
    ui.spacing();
    if ui.push_button("Close") || ui.is_key_pressed_no_repeat(Key::Escape) {
        ui.close_current_popup();
    }
}
