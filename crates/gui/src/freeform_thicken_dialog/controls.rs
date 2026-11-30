// SPDX-License-Identifier: GPL-2.0-only
//! Controls for the dockable Freeform Thicken dialog: Body, Type, Thickness, Direction, and OK/Cancel (#3918).
use super::FreeformThickenDialog;
use super::types::{
    GuiFreeformThickenAction, GuiFreeformThickenDirectionMode, GuiFreeformThickenPickTarget,
    GuiFreeformThickenPreview, GuiFreeformThickenRequest,
};
use crate::freeform_box_dialog::parse_length_cm;
use crate::widget_abi;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::feature::freeform::FreeformThickenType;

const LABEL_COL_WIDTH: f32 = 88.0;

impl FreeformThickenDialog {
    pub(super) fn draw_body(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.draw_body_selector(ui, actions);
        self.draw_type_section(ui);
        self.draw_thickness_row(ui);
        self.draw_direction_section(ui, actions);
        if let Some(preview) = &state.freeform_thicken_preview
            && let GuiFreeformThickenPreview::Failed(msg) = &preview.result
        {
            ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {msg}"));
        }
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
            let selected = self.thicken_type == kind;
            if toggle_button(ui, kind.label(), selected, [btn_w, 22.0]) {
                self.thicken_type = kind;
            }
        }
    }

    fn draw_thickness_row(&mut self, ui: &Ui) {
        let valid = parse_length_cm(&self.thickness_text).is_some();
        let err = crate::theme::error_accent(ui);
        ui.align_text_to_frame_padding();
        ui.text("Thickness");
        ui.same_line_with_pos(LABEL_COL_WIDTH);
        let _t = (!valid).then(|| widget_abi::push_style_color(ui, imgui::StyleColor::Text, err));
        let _b = (!valid).then(|| widget_abi::push_style_color(ui, imgui::StyleColor::Border, err));
        ui.set_next_item_width(ui.content_region_avail()[0].max(80.0));
        ui.input_text("##ff-thicken-thickness", &mut self.thickness_text)
            .build();
    }

    fn draw_direction_section(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        ui.align_text_to_frame_padding();
        ui.text("Direction");
        ui.same_line_with_pos(LABEL_COL_WIDTH);
        let avail = ui.content_region_avail()[0].max(120.0);
        let half = ((avail - 4.0) * 0.5).floor().max(52.0);
        if toggle_button(
            ui,
            "Normal",
            self.direction_mode == GuiFreeformThickenDirectionMode::Normal,
            [half, 22.0],
        ) {
            self.direction_mode = GuiFreeformThickenDirectionMode::Normal;
            if self.body_index.is_none() {
                self.pick_target = GuiFreeformThickenPickTarget::Body;
                actions.push(GuiShellAction::FreeformThicken(
                    GuiFreeformThickenAction::SetPickTarget(GuiFreeformThickenPickTarget::Body),
                ));
            }
        }
        ui.same_line_with_spacing(0.0, 4.0);
        if toggle_button(
            ui,
            "Axis",
            self.direction_mode == GuiFreeformThickenDirectionMode::Axis,
            [half, 22.0],
        ) {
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

    pub(super) fn draw_footer(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        request: Option<&GuiFreeformThickenRequest>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        ui.separator();
        let ready = request.is_some_and(|req| {
            state
                .freeform_thicken_preview
                .as_ref()
                .is_some_and(|preview| {
                    preview.request == *req
                        && matches!(preview.result, GuiFreeformThickenPreview::Ready)
                })
        });
        let avail = ui.content_region_avail()[0].max(120.0);
        let btn_w = ((avail - 6.0) * 0.5).floor().max(56.0);
        {
            let _disabled = ui.begin_disabled(!ready);
            if widget_abi::button(ui, "OK", [btn_w, 24.0])
                && let Some(req) = request.cloned()
            {
                actions.push(GuiShellAction::FreeformThicken(
                    GuiFreeformThickenAction::Commit(Box::new(req)),
                ));
                self.close_after_commit();
            }
        }
        ui.same_line_with_spacing(0.0, 6.0);
        if widget_abi::button(ui, "Cancel", [btn_w, 24.0]) {
            self.close(actions);
        }
    }
}

fn selector_pill(ui: &Ui, label: &str, populated: bool, active: bool, size: [f32; 2]) -> bool {
    let color = if active {
        ui.style_color(imgui::StyleColor::ButtonActive)
    } else if populated {
        [0.24, 0.44, 0.66, 0.9]
    } else {
        ui.style_color(imgui::StyleColor::Button)
    };
    let _c = widget_abi::push_style_color(ui, imgui::StyleColor::Button, color);
    widget_abi::button(ui, label, size)
}

fn toggle_button(ui: &Ui, label: &str, selected: bool, size: [f32; 2]) -> bool {
    let color = if selected {
        ui.style_color(imgui::StyleColor::ButtonActive)
    } else {
        ui.style_color(imgui::StyleColor::Button)
    };
    let _c = widget_abi::push_style_color(ui, imgui::StyleColor::Button, color);
    widget_abi::button(ui, label, size)
}
