// SPDX-License-Identifier: GPL-2.0-only
//! Transient iPart Options modal for part-number and member-name generation controls.
use crate::declarative::view_models::ipart::GuiIpartNamingOptions as IpartNamingOptions;
use imgui::Ui;

pub(super) const OPTIONS_TITLE: &str = "iPart Options";

#[derive(Clone, Debug, Default)]
pub(super) struct IpartOptionsDraft {
    pub(super) open_requested: bool,
    pub(super) active: bool,
    pub(super) naming: IpartNamingOptions,
}

impl IpartOptionsDraft {
    pub(super) fn request_open(&mut self, current: &IpartNamingOptions) {
        self.naming = current.clone();
        self.open_requested = true;
        self.active = true;
    }

    pub(super) fn draw(&mut self, ui: &Ui) -> Option<IpartNamingOptions> {
        if !self.active {
            return None;
        }
        if self.open_requested {
            ui.open_popup(OPTIONS_TITLE);
            self.open_requested = false;
        }
        let mut accepted = None;
        let mut closed = false;
        if let Some(_popup) = ui
            .modal_popup_config(OPTIONS_TITLE)
            .always_auto_resize(true)
            .begin_popup()
        {
            ui.text("Part Number Generation");
            ui.separator();
            draw_group(
                ui,
                "pn",
                &mut self.naming.part_number_prefix,
                &mut self.naming.part_number_separator,
                &mut self.naming.part_number_start,
                &mut self.naming.part_number_increment,
                &mut self.naming.part_number_digits,
            );
            ui.text(format!(
                "Part Number Preview: {}",
                self.naming.format_part_number(0)
            ));
            ui.spacing();
            ui.text("Member Name Generation");
            ui.separator();
            draw_group(
                ui,
                "mn",
                &mut self.naming.member_name_prefix,
                &mut self.naming.member_name_separator,
                &mut self.naming.member_name_start,
                &mut self.naming.member_name_increment,
                &mut self.naming.member_name_digits,
            );
            ui.text(format!(
                "Member Name Preview: {}",
                self.naming.format_member_name(0)
            ));
            ui.separator();
            if ui.button("OK") {
                accepted = Some(self.naming.clone());
                closed = true;
                ui.close_current_popup();
            }
            ui.same_line();
            if ui.button("Cancel") {
                closed = true;
                ui.close_current_popup();
            }
        }
        if closed {
            self.active = false;
        }
        accepted
    }
}

fn draw_group(
    ui: &Ui,
    id: &str,
    prefix: &mut String,
    separator: &mut String,
    start: &mut u32,
    increment: &mut u32,
    digits: &mut u8,
) {
    let _token = ui.push_id(id);
    ui.set_next_item_width(140.);
    ui.input_text("Prefix", prefix).build();
    ui.same_line();
    ui.set_next_item_width(50.);
    ui.input_text("Separator", separator).build();

    let mut start_val = *start as i32;
    ui.set_next_item_width(70.);
    if ui.input_int("Start", &mut start_val).build() {
        *start = start_val.max(0) as u32;
    }
    ui.same_line();
    let mut inc_val = *increment as i32;
    ui.set_next_item_width(70.);
    if ui.input_int("Increment", &mut inc_val).build() {
        *increment = inc_val.max(1) as u32;
    }
    ui.same_line();
    let mut dig_val = i32::from(*digits);
    ui.set_next_item_width(70.);
    if ui.input_int("Digits", &mut dig_val).build() {
        *digits = dig_val.clamp(1, 8) as u8;
    }
}
