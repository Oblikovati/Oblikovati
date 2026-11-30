// SPDX-License-Identifier: GPL-2.0-only
//! Controls for the dockable Freeform Quadball dialog: Placement, Radius, Faces (Span), Symmetry, and OK/Cancel (#3918).
use super::types::{
    GuiFreeformQuadballAction, GuiFreeformQuadballPickTarget, GuiFreeformQuadballPreview,
    GuiFreeformQuadballRequest,
};
use super::{FreeformQuadballDialog, format_quadball_faces, parse_quadball_faces};
use crate::freeform_box_dialog::parse_length_cm;
use crate::widget_abi;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::feature::freeform::{
    DEFAULT_QUADBALL_FACES, MAX_QUADBALL_FACES, MIN_QUADBALL_FACES,
};

const LABEL_COL_WIDTH: f32 = 84.0;

impl FreeformQuadballDialog {
    pub(super) fn draw_body(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.draw_placement_section(ui, actions);
        draw_radius_row(ui, &mut self.radius_text);
        draw_faces_row(ui, &mut self.faces_text);
        self.draw_symmetry_section(ui);
        if let Some(preview) = &state.freeform_quadball_preview
            && let GuiFreeformQuadballPreview::Failed(msg) = &preview.result
        {
            ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {msg}"));
        }
    }

    fn draw_placement_section(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        let avail = ui.content_region_avail()[0].max(120.0);
        let half = ((avail - 4.0) * 0.5).floor().max(56.0);
        let plane_label = if self.plane.is_some() {
            format!("{}##ff-qb-plane", self.plane_label)
        } else {
            "Select Plane##ff-qb-plane".to_string()
        };
        if selector_pill(
            ui,
            &plane_label,
            self.plane.is_some(),
            self.pick_target == GuiFreeformQuadballPickTarget::Plane,
            [half, 22.0],
        ) {
            self.pick_target = GuiFreeformQuadballPickTarget::Plane;
            widget_abi::release_keyboard_focus(ui);
            actions.push(GuiShellAction::FreeformQuadball(
                GuiFreeformQuadballAction::SetPickTarget(GuiFreeformQuadballPickTarget::Plane),
            ));
        }
        ui.same_line_with_spacing(0.0, 4.0);
        let center_label = if self.center_cm.is_some() {
            "Center Set##ff-qb-center"
        } else {
            "Select Center##ff-qb-center"
        };
        if selector_pill(
            ui,
            center_label,
            self.center_cm.is_some(),
            self.pick_target == GuiFreeformQuadballPickTarget::Center,
            [half, 22.0],
        ) {
            self.pick_target = GuiFreeformQuadballPickTarget::Center;
            widget_abi::release_keyboard_focus(ui);
            actions.push(GuiShellAction::FreeformQuadball(
                GuiFreeformQuadballAction::SetPickTarget(GuiFreeformQuadballPickTarget::Center),
            ));
        }
    }

    fn draw_symmetry_section(&mut self, ui: &Ui) {
        ui.text("Symmetry");
        ui.checkbox("X##ff-qb-sym-x", &mut self.symmetry_x);
        ui.same_line_with_spacing(0.0, 12.0);
        ui.checkbox("Y##ff-qb-sym-y", &mut self.symmetry_y);
        ui.same_line_with_spacing(0.0, 12.0);
        ui.checkbox("Z##ff-qb-sym-z", &mut self.symmetry_z);
    }

    pub(super) fn draw_footer(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        request: Option<&GuiFreeformQuadballRequest>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        ui.separator();
        let ready = request.is_some_and(|req| {
            state
                .freeform_quadball_preview
                .as_ref()
                .is_some_and(|preview| {
                    preview.request == *req
                        && matches!(preview.result, GuiFreeformQuadballPreview::Ready)
                })
        });
        let avail = ui.content_region_avail()[0].max(120.0);
        let btn_w = ((avail - 6.0) * 0.5).floor().max(56.0);
        {
            let _disabled = ui.begin_disabled(!ready);
            if widget_abi::button(ui, "OK", [btn_w, 24.0])
                && let Some(req) = request.cloned()
            {
                actions.push(GuiShellAction::FreeformQuadball(
                    GuiFreeformQuadballAction::Commit(Box::new(req)),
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

fn draw_radius_row(ui: &Ui, value: &mut String) {
    let valid = parse_length_cm(value).is_some();
    let err = crate::theme::error_accent(ui);
    ui.align_text_to_frame_padding();
    ui.text("Radius");
    ui.same_line_with_pos(LABEL_COL_WIDTH);
    let _t = (!valid).then(|| widget_abi::push_style_color(ui, imgui::StyleColor::Text, err));
    let _b = (!valid).then(|| widget_abi::push_style_color(ui, imgui::StyleColor::Border, err));
    ui.set_next_item_width(ui.content_region_avail()[0].max(80.0));
    ui.input_text("##ff-qb-radius", value).build();
}

fn draw_faces_row(ui: &Ui, value: &mut String) {
    let parsed = parse_quadball_faces(value);
    let valid = parsed.is_some();
    ui.align_text_to_frame_padding();
    ui.text("Faces");
    ui.same_line_with_pos(LABEL_COL_WIDTH);
    let avail = ui.content_region_avail()[0].max(96.0);
    let step_w = 22.0;
    let field_w = (avail - step_w * 2.0 - 8.0).max(40.0);
    let err = crate::theme::error_accent(ui);
    let _t = (!valid).then(|| widget_abi::push_style_color(ui, imgui::StyleColor::Text, err));
    ui.set_next_item_width(field_w);
    ui.input_text("##ff-qb-faces", value).build();
    if !ui.is_item_active()
        && let Some(count) = parse_quadball_faces(value)
    {
        let normalized = format_quadball_faces(count);
        if *value != normalized {
            *value = normalized;
        }
    }
    ui.same_line_with_spacing(0.0, 4.0);
    if widget_abi::button(ui, "-##ff-qb-faces-dec", [step_w, 22.0]) {
        let next = parsed
            .unwrap_or(DEFAULT_QUADBALL_FACES)
            .saturating_sub(1)
            .max(MIN_QUADBALL_FACES);
        *value = format_quadball_faces(next);
    }
    ui.same_line_with_spacing(0.0, 4.0);
    if widget_abi::button(ui, "+##ff-qb-faces-inc", [step_w, 22.0]) {
        let next = (parsed.unwrap_or(DEFAULT_QUADBALL_FACES) + 1).min(MAX_QUADBALL_FACES);
        *value = format_quadball_faces(next);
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
