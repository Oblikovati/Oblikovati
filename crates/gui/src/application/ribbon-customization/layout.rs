// SPDX-License-Identifier: GPL-2.0-only
//! Layout of the Customize window and its command lists.
use super::{RibbonCustomization, Ui};
use crate::accessible_controls::AccessibleControls;
use imgui::StyleVar;

const DEFAULT_SIZE: [f32; 2] = [760., 590.];
const TARGET_OPTIONS_X: [f32; 2] = [132., 180.];

const TARGET_OPTIONS: [&str; 2] = ["Large", "Text"];

/// One check box in the row of a staged command.
pub(super) struct OptionCell<'a> {
    option: &'a str,
    row: usize,
    command: &'a str,
}

impl<'a> OptionCell<'a> {
    pub(super) fn new(option: &'a str, row: usize, command: &'a str) -> Self {
        Self {
            option,
            row,
            command,
        }
    }

    /// The column title is far from the check box, thus its name has the option and the command.
    pub(super) fn draw(&self, ui: &Ui, row_x: f32, value: &mut bool) -> bool {
        let column = TARGET_OPTIONS.iter().position(|it| *it == self.option);
        same_row_at(ui, row_x + TARGET_OPTIONS_X[column.unwrap_or(0)]);
        let name = format!("{}: {}", self.option, self.command);
        let _name = crate::declarative::accessible_values::name_hidden_caption(&name);
        ui.check_row(format!("##{}-{}", self.option, self.row), value)
    }
}

pub(super) fn source_sort_header(ui: &Ui, width: f32) -> bool {
    let padding_x = ui.clone_style().frame_padding[0];
    let _padding = ui.push_style_var(StyleVar::FramePadding([padding_x, 0.]));
    let _align = ui.push_style_var(StyleVar::ButtonTextAlign([0., 0.5]));
    ui.sign_button("Name##available-sort", "Name", [width, 0.])
}

pub(super) fn target_headings(ui: &Ui) {
    let origin = ui.cursor_pos()[0] + ui.clone_style().window_padding[0];
    ui.plain_text("Name");
    for (offset, label) in TARGET_OPTIONS_X.into_iter().zip(TARGET_OPTIONS) {
        let center = origin + offset + ui.frame_height() * 0.5;
        same_row_at(ui, center - ui.calc_text_size(label)[0] * 0.5);
        ui.plain_text(label);
    }
}

pub(super) fn same_row_at(ui: &Ui, x: f32) {
    ui.same_line();
    crate::widget_abi::cursor_position(ui, [x, ui.cursor_pos()[1]]);
}

pub(super) fn fit_window(ui: &Ui) {
    crate::widget_abi::fit_dialog_beside(
        ui,
        "Customize",
        [340., 185.],
        DEFAULT_SIZE,
        (c"Shell", 360.),
    );
}

pub(super) fn list_size(ui: &Ui, default_width: f32, minimum_width: f32) -> [f32; 2] {
    let [width, height] = ui.window_size();
    [
        (default_width + (width - DEFAULT_SIZE[0]) * 0.5).max(minimum_width),
        (200. + height - DEFAULT_SIZE[1]).max(80.),
    ]
}

impl RibbonCustomization {
    pub(super) fn tabs(&mut self, ui: &Ui) {
        self.ribbon_tab_active = false;
        self.marking_selector_open = false;
        if let Some(_tabs) = ui.tab_bar("##customize-tabs") {
            if let Some(_ribbon) = ui.page_tab("Ribbon") {
                self.ribbon_tab_active = true;
                ui.plain_text("Customize user commands");
                self.lists(ui);
            }
            if let Some(_keyboard) = ui.page_tab("Keyboard") {
                self.keyboard_catalog(ui);
            }
            if let Some(_marking) = ui.page_tab("Marking Menu") {
                self.marking_editor(ui);
            }
        }
    }

    fn lists(&mut self, ui: &Ui) {
        ui.group(|| self.source_list(ui));
        ui.same_line();
        ui.group(|| self.transfer(ui));
        ui.same_line();
        ui.group(|| self.target_list(ui));
        ui.same_line();
        ui.group(|| self.reorder(ui));
    }
}
