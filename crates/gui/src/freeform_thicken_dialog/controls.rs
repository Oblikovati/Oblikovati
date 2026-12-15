// SPDX-License-Identifier: GPL-2.0-only
//! Controls for the dockable Freeform Thicken dialog: Body, Type, Thickness, Direction, and OK/Cancel (#3918).
use super::FreeformThickenDialog;
use super::types::{
    GuiFreeformThickenAction, GuiFreeformThickenDirectionMode, GuiFreeformThickenPickTarget,
    GuiFreeformThickenPreview,
};
use crate::declarative::view_models::feature::FreeformThickenType;
use crate::feature_properties::freeform::{
    draw_failed_preview, draw_length_row, draw_two_way_toggle, selector_pill, toggle_button,
};
use crate::widget_abi;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

const LABEL_COL_WIDTH: f32 = 88.0;

impl FreeformThickenDialog {
    pub(super) fn draw_controls(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.draw_body_selector(ui, actions);
        self.draw_type_section(ui);
        draw_length_row(
            ui,
            "Thickness",
            "##ff-thicken-thickness",
            &mut self.thickness_text,
            LABEL_COL_WIDTH,
        );
        self.draw_direction_section(ui, actions);
        let failed = state
            .freeform_thicken_preview
            .as_ref()
            .and_then(|p| match &p.result {
                GuiFreeformThickenPreview::Failed(msg) => Some(msg.as_str()),
                _ => None,
            });
        draw_failed_preview(ui, failed);
    }

    fn draw_body_selector(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        ui.align_text_to_frame_padding();
        ui.text("Body");
        ui.same_line_with_pos(LABEL_COL_WIDTH);
        let avail = ui.content_region_avail()[0].max(96.0);
        let label = if self.body_index.is_some() {
            format!("{}##ff-thicken-body", self.body_label)
        } else {
            "Select Body##ff-thicken-body".to_string()
        };
        if selector_pill(
            ui,
            &label,
            self.body_index.is_some(),
            self.pick_target == GuiFreeformThickenPickTarget::Body,
            [avail, 22.0],
        ) {
            self.pick_target = GuiFreeformThickenPickTarget::Body;
            widget_abi::release_keyboard_focus(ui);
            actions.push(GuiShellAction::FreeformThicken(
                GuiFreeformThickenAction::SetPickTarget(GuiFreeformThickenPickTarget::Body),
            ));
        }
    }

    fn draw_type_section(&mut self, ui: &Ui) {
        ui.align_text_to_frame_padding();
        ui.text("Type");
        ui.same_line_with_pos(LABEL_COL_WIDTH);
        let avail = ui.content_region_avail()[0].max(150.0);
        let btn_w = ((avail - 8.0) / 3.0).floor().max(44.0);
        let _disabled = ui.begin_disabled(self.body_index.is_some());
        for (idx, kind) in [
            FreeformThickenType::Sharp,
            FreeformThickenType::Soft,
            FreeformThickenType::NoEdge,
        ]
        .into_iter()
        .enumerate()
        {
            if idx > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            if toggle_button(ui, kind.label(), self.thicken_type == kind, [btn_w, 22.0]) {
                self.thicken_type = kind;
            }
        }
    }

    fn draw_direction_section(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        ui.align_text_to_frame_padding();
        ui.text("Direction");
        ui.same_line_with_pos(LABEL_COL_WIDTH);
        let (normal, axis) = draw_two_way_toggle(
            ui,
            (
                "Normal",
                self.direction_mode == GuiFreeformThickenDirectionMode::Normal,
            ),
            (
                "Axis",
                self.direction_mode == GuiFreeformThickenDirectionMode::Axis,
            ),
        );
        if normal {
            self.direction_mode = GuiFreeformThickenDirectionMode::Normal;
            if self.body_index.is_none() {
                self.pick_target = GuiFreeformThickenPickTarget::Body;
                actions.push(GuiShellAction::FreeformThicken(
                    GuiFreeformThickenAction::SetPickTarget(GuiFreeformThickenPickTarget::Body),
                ));
            }
        }
        if axis {
            self.direction_mode = GuiFreeformThickenDirectionMode::Axis;
            if self.axis.is_none() {
                self.pick_target = GuiFreeformThickenPickTarget::Axis;
                actions.push(GuiShellAction::FreeformThicken(
                    GuiFreeformThickenAction::SetPickTarget(GuiFreeformThickenPickTarget::Axis),
                ));
            }
        }

        if self.direction_mode == GuiFreeformThickenDirectionMode::Axis {
            ui.align_text_to_frame_padding();
            ui.text("Axis");
            ui.same_line_with_pos(LABEL_COL_WIDTH);
            let axis_w = ui.content_region_avail()[0].max(96.0);
            let axis_text = if self.axis.is_some() {
                format!("{}##ff-thicken-axis", self.axis_label)
            } else {
                "Select Axis##ff-thicken-axis".to_string()
            };
            if selector_pill(
                ui,
                &axis_text,
                self.axis.is_some(),
                self.pick_target == GuiFreeformThickenPickTarget::Axis,
                [axis_w, 22.0],
            ) {
                self.pick_target = GuiFreeformThickenPickTarget::Axis;
                widget_abi::release_keyboard_focus(ui);
                actions.push(GuiShellAction::FreeformThicken(
                    GuiFreeformThickenAction::SetPickTarget(GuiFreeformThickenPickTarget::Axis),
                ));
            }
        }

        ui.align_text_to_frame_padding();
        ui.text("Flip");
        ui.same_line_with_pos(LABEL_COL_WIDTH);
        let flip_w = ui.content_region_avail()[0].max(96.0);
        if toggle_button(ui, "Reverse Direction", self.reverse, [flip_w, 22.0]) {
            self.reverse = !self.reverse;
        }
    }
}
