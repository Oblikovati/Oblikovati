// SPDX-License-Identifier: GPL-2.0-only
//! Text Box orientation selector and Background Fill (Fill Color) modal for Format Text.
use super::GuiSketchTextDraft;
use imgui::{Key, Ui};

const FILL_COLOR_TITLE: &str = "Fill Color";

/// Four box orientation choices; the second (`270°`) makes RIGHT-view (YZ) text horizontal.
const ORIENTATIONS: [(u16, &str); 4] = [
    (0, "0° (Right)"),
    (270, "270° (Up)"),
    (180, "180° (Left)"),
    (90, "90° (Down)"),
];

pub(super) struct TextBoxControls {
    text_box_enabled: bool,
    fill_dialog_open: bool,
    request_fill_popup: bool,
    sheet_color: bool,
    fill_color: [f32; 3],
}

impl Default for TextBoxControls {
    fn default() -> Self {
        Self {
            text_box_enabled: false,
            fill_dialog_open: false,
            request_fill_popup: false,
            sheet_color: true,
            fill_color: [1., 1., 1.],
        }
    }
}

impl TextBoxControls {
    pub(super) fn draw(&mut self, ui: &Ui, draft: &mut GuiSketchTextDraft) -> bool {
        let mut changed = false;
        if crate::widget_abi::toggle_button(ui, "Text Box", [0.; 2], self.text_box_enabled) {
            self.text_box_enabled = !self.text_box_enabled;
        }
        ui.same_line();
        {
            let _disabled = ui.begin_disabled(!self.text_box_enabled);
            ui.set_next_item_width(135.);
            let current = current_orientation(&draft.rotation_degrees);
            let preview = ORIENTATIONS
                .iter()
                .find(|(deg, _)| Some(*deg) == current)
                .map_or("Orientation", |(_, label)| *label);
            if let Some(_combo) = ui.begin_combo("##text-box-orientation", preview) {
                for (deg, label) in ORIENTATIONS {
                    if ui
                        .selectable_config(label)
                        .selected(current == Some(deg))
                        .build()
                    {
                        draft.rotation_degrees = deg.to_string();
                        changed = true;
                    }
                }
            }
        }
        ui.same_line();
        if ui.button("Background Fill") {
            self.fill_dialog_open = true;
            self.request_fill_popup = true;
        }
        self.draw_fill_color_modal(ui);
        changed
    }

    fn draw_fill_color_modal(&mut self, ui: &Ui) {
        if !self.fill_dialog_open {
            return;
        }
        if std::mem::take(&mut self.request_fill_popup) {
            ui.open_popup(FILL_COLOR_TITLE);
        }
        let Some(_popup) = ui
            .modal_popup_config(FILL_COLOR_TITLE)
            .always_auto_resize(true)
            .begin_popup()
        else {
            return;
        };
        ui.checkbox("Sheet Color", &mut self.sheet_color);
        {
            let _disabled = ui.begin_disabled(self.sheet_color);
            ui.color_edit3("Custom Color", &mut self.fill_color);
        }
        if ui.button("OK") {
            self.fill_dialog_open = false;
            ui.close_current_popup();
        }
        ui.same_line();
        if ui.button("Cancel") || ui.is_key_pressed_no_repeat(Key::Escape) {
            self.fill_dialog_open = false;
            ui.close_current_popup();
        }
    }
}

fn current_orientation(degrees: &str) -> Option<u16> {
    let angle = degrees.trim().parse::<f64>().ok()?.rem_euclid(360.);
    ORIENTATIONS
        .iter()
        .find_map(|(deg, _)| (f64::from(*deg) == angle).then_some(*deg))
}
