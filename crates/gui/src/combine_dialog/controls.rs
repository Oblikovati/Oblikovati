// SPDX-License-Identifier: GPL-2.0-only
//! Selector pills, Boolean operation controls, footer, and Edit Combine Feature error modal (#3918).
use super::types::{GuiCombineAction, GuiCombinePickMode, GuiCombinePreview};
use super::{CombineDialog, EDIT_ERROR_TITLE};
use crate::GuiShellAction;
use crate::declarative::view_models::feature::CombineOperation;
use crate::widget_abi;
use imgui::Ui;

impl CombineDialog {
    pub(super) fn draw_input_geometry(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        let header_label = if self.input_geometry_open {
            "v Input Geometry"
        } else {
            "> Input Geometry"
        };
        if widget_abi::selectable(ui, header_label, false, false) {
            self.input_geometry_open = !self.input_geometry_open;
        }
        if !self.input_geometry_open {
            return;
        }
        self.draw_base_row(ui, actions);
        self.draw_tool_row(ui, actions);
    }

    fn draw_base_row(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        crate::theme::property_label(ui, "Basebody");
        let has_base = self.base_body.is_some();
        let active = self.pick_mode == GuiCombinePickMode::Base;
        let label = if has_base {
            "1 Solid##combine-base-pill"
        } else {
            "Select Solid##combine-base-pill"
        };
        let avail = ui.content_region_avail()[0];
        let clear_w = if has_base { 46.0 } else { 0.0 };
        let pill_w = (avail - clear_w - if has_base { 4.0 } else { 0.0 }).max(80.0);
        if selector_pill(ui, label, has_base, active, [pill_w, 22.0]) {
            self.pick_mode = GuiCombinePickMode::Base;
            actions.push(GuiShellAction::Combine(GuiCombineAction::SetPickMode(
                self.pick_mode,
            )));
        }
        if has_base {
            ui.same_line_with_spacing(0.0, 4.0);
            if widget_abi::button(ui, "Clear##combine-base-clear", [clear_w, 22.0]) {
                self.base_body = None;
                self.pick_mode = GuiCombinePickMode::Base;
                actions.push(GuiShellAction::Combine(GuiCombineAction::SetPickMode(
                    self.pick_mode,
                )));
            }
        }
    }

    fn draw_tool_row(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        crate::theme::property_label(ui, "Toolbodies");
        let count = self.tool_bodies.len();
        let has_tools = count > 0;
        let active = self.pick_mode == GuiCombinePickMode::Toolbodies;
        let label = match count {
            0 => "Select Solids##combine-tool-pill".to_string(),
            1 => "1 Solid##combine-tool-pill".to_string(),
            n => format!("{n} Solids##combine-tool-pill"),
        };
        let avail = ui.content_region_avail()[0];
        let clear_w = if has_tools { 46.0 } else { 0.0 };
        let pill_w = (avail - clear_w - if has_tools { 4.0 } else { 0.0 }).max(80.0);
        if selector_pill(ui, &label, has_tools, active, [pill_w, 22.0]) {
            self.pick_mode = GuiCombinePickMode::Toolbodies;
            actions.push(GuiShellAction::Combine(GuiCombineAction::SetPickMode(
                self.pick_mode,
            )));
        }
        if has_tools {
            ui.same_line_with_spacing(0.0, 4.0);
            if widget_abi::button(ui, "Clear##combine-tool-clear", [clear_w, 22.0]) {
                self.tool_bodies.clear();
                self.pick_mode = GuiCombinePickMode::Toolbodies;
                actions.push(GuiShellAction::Combine(GuiCombineAction::SetPickMode(
                    self.pick_mode,
                )));
            }
        }
    }

    pub(super) fn draw_output_controls(&mut self, ui: &Ui) {
        ui.text("Output");
        ui.text("Operation");
        let avail = ui.content_region_avail()[0].max(210.0);
        let btn_w = ((avail - 8.0) / 3.0).max(66.0);
        for (idx, (op, label)) in [
            (CombineOperation::Join, "Join"),
            (CombineOperation::Cut, "Cut"),
            (CombineOperation::Intersect, "Intersect"),
        ]
        .into_iter()
        .enumerate()
        {
            if idx > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            if op_toggle_button(ui, label, self.operation == op, [btn_w, 22.0]) {
                self.operation = op;
            }
        }
        ui.spacing();
        ui.checkbox("Keep Toolbodies", &mut self.keep_toolbodies);
    }

    pub(super) fn draw_edit_error_modal(&mut self, ui: &Ui) -> bool {
        crate::feature_properties::part_dialog::draw_edit_error_modal(
            ui,
            EDIT_ERROR_TITLE,
            "Problems occurred while executing the Edit Combine Feature command.",
            &mut self.edit_error,
            &mut self.edit_error_open,
        )
    }
}

crate::feature_properties::part_dialog_macros::impl_part_commit_footer! {
    dialog: CombineDialog,
    shell_variant: Combine,
    action: GuiCombineAction,
    preview_field: combine_preview,
    preview_ty: GuiCombinePreview,
    error_field: edit_error,
    complete: |this| this.base_body.is_some() && !this.tool_bodies.is_empty(),
    enter_submitted: |_| false
}

use crate::feature_properties::part_dialog::feature_selector_pill as selector_pill;

fn op_toggle_button(ui: &Ui, label: &str, selected: bool, size: [f32; 2]) -> bool {
    crate::feature_properties::feature_controls::toggle_button(ui, label, selected, false, size)
}
