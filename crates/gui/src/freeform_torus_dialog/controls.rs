// SPDX-License-Identifier: GPL-2.0-only
//! Controls for the dockable Freeform Torus dialog: Placement, Size, Faces, Symmetry, and OK/Cancel (#3918).
use super::types::{GuiFreeformTorusAction, GuiFreeformTorusPreview, GuiFreeformTorusRequest};
use super::{FreeformTorusDialog, parse_length_cm, parse_torus_faces_count};
use crate::widget_abi;
use crate::{GuiCommandState, GuiFreeformBoxPickTarget, GuiShellAction};
use imgui::Ui;
use oblikovati_model::feature::freeform::{MAX_TORUS_FACES, MIN_TORUS_FACES};

const LABEL_COL_WIDTH: f32 = 96.0;

impl FreeformTorusDialog {
    pub(super) fn draw_body(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.draw_placement_section(ui, actions);
        self.draw_size_section(ui);
        self.draw_faces_section(ui);
        self.draw_symmetry_section(ui);
        if let Some(preview) = &state.freeform_torus_preview
            && let GuiFreeformTorusPreview::Failed(msg) = &preview.result
        {
            ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {msg}"));
        }
    }

    fn draw_placement_section(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        let avail = ui.content_region_avail()[0].max(120.0);
        let half = ((avail - 4.0) * 0.5).floor().max(56.0);
        let plane_label = if self.plane.is_some() {
            format!("{}##ff-torus-plane", self.plane_label)
        } else {
            "Select Plane##ff-torus-plane".to_string()
        };
        if selector_pill(
            ui,
            &plane_label,
            self.plane.is_some(),
            self.pick_target == GuiFreeformBoxPickTarget::Plane,
            [half, 22.0],
        ) {
            self.pick_target = GuiFreeformBoxPickTarget::Plane;
            widget_abi::release_keyboard_focus(ui);
            actions.push(GuiShellAction::FreeformTorus(
                GuiFreeformTorusAction::SetPickTarget(GuiFreeformBoxPickTarget::Plane),
            ));
        }
        ui.same_line_with_spacing(0.0, 4.0);
        let center_label = if self.center_cm.is_some() {
            "Center Set##ff-torus-center"
        } else {
            "Select Center##ff-torus-center"
        };
        if selector_pill(
            ui,
            center_label,
            self.center_cm.is_some(),
            self.pick_target == GuiFreeformBoxPickTarget::Center,
            [half, 22.0],
        ) {
            self.pick_target = GuiFreeformBoxPickTarget::Center;
            widget_abi::release_keyboard_focus(ui);
            actions.push(GuiShellAction::FreeformTorus(
                GuiFreeformTorusAction::SetPickTarget(GuiFreeformBoxPickTarget::Center),
            ));
        }
    }

    fn draw_size_section(&mut self, ui: &Ui) {
        draw_length_row(ui, "Radius", "##ff-torus-radius", &mut self.radius_text);
        draw_length_row(ui, "Ring", "##ff-torus-ring", &mut self.ring_text);
    }

    fn draw_faces_section(&mut self, ui: &Ui) {
        draw_faces_row(
            ui,
            "Radius Faces",
            "##ff-torus-r-faces",
            &mut self.radius_faces_text,
            8,
        );
        draw_faces_row(
            ui,
            "Ring Faces",
            "##ff-torus-ring-faces",
            &mut self.ring_faces_text,
            4,
        );
    }

    fn draw_symmetry_section(&mut self, ui: &Ui) {
        ui.checkbox("X Symmetry", &mut self.symmetry_x);
        ui.same_line_with_spacing(0.0, 6.0);
        ui.checkbox("Y Symmetry", &mut self.symmetry_y);
        ui.checkbox("Z Symmetry", &mut self.symmetry_z);
    }

    pub(super) fn draw_footer(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        request: Option<&GuiFreeformTorusRequest>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        ui.separator();
        let ready = request.is_some_and(|req| {
            state
                .freeform_torus_preview
                .as_ref()
                .is_some_and(|preview| {
                    preview.request == *req
                        && matches!(preview.result, GuiFreeformTorusPreview::Ready)
                })
        });
        let avail = ui.content_region_avail()[0].max(120.0);
        let btn_w = ((avail - 6.0) * 0.5).floor().max(56.0);
        {
            let _disabled = ui.begin_disabled(!ready);
            if widget_abi::button(ui, "OK", [btn_w, 24.0])
                && let Some(req) = request.cloned()
            {
                actions.push(GuiShellAction::FreeformTorus(
                    GuiFreeformTorusAction::Commit(Box::new(req)),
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

fn draw_length_row(ui: &Ui, label: &str, id: &str, value: &mut String) {
    let valid = parse_length_cm(value).is_some();
    let err = crate::theme::error_accent(ui);
    ui.align_text_to_frame_padding();
    ui.text(label);
    ui.same_line_with_pos(LABEL_COL_WIDTH);
    let _t = (!valid).then(|| widget_abi::push_style_color(ui, imgui::StyleColor::Text, err));
    let _b = (!valid).then(|| widget_abi::push_style_color(ui, imgui::StyleColor::Border, err));
    ui.set_next_item_width(ui.content_region_avail()[0].max(80.0));
    ui.input_text(id, value).build();
}

fn draw_faces_row(ui: &Ui, label: &str, id: &str, value: &mut String, fallback: u32) {
    let parsed = parse_torus_faces_count(value);
    let valid = parsed.is_some();
    ui.align_text_to_frame_padding();
    ui.text(label);
    ui.same_line_with_pos(LABEL_COL_WIDTH);
    let avail = ui.content_region_avail()[0].max(96.0);
    let step_w = 22.0;
    let field_w = (avail - step_w * 2.0 - 8.0).max(40.0);
    let err = crate::theme::error_accent(ui);
    let _t = (!valid).then(|| widget_abi::push_style_color(ui, imgui::StyleColor::Text, err));
    ui.set_next_item_width(field_w);
    ui.input_text(id, value).build();
    ui.same_line_with_spacing(0.0, 4.0);
    if widget_abi::button(ui, &format!("-{id}-dec"), [step_w, 22.0]) {
        let next = parsed
            .unwrap_or(fallback)
            .saturating_sub(1)
            .max(MIN_TORUS_FACES);
        *value = next.to_string();
    }
    ui.same_line_with_spacing(0.0, 4.0);
    if widget_abi::button(ui, &format!("+{id}-inc"), [step_w, 22.0]) {
        let next = (parsed.unwrap_or(fallback) + 1).min(MAX_TORUS_FACES);
        *value = next.to_string();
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
