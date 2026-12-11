// SPDX-License-Identifier: GPL-2.0-only
//! Controls for the dockable Freeform Quadball dialog: Placement, Radius, Faces (Span), Symmetry, and OK/Cancel (#3918).
use super::types::{
    GuiFreeformQuadballAction, GuiFreeformQuadballPickTarget, GuiFreeformQuadballPreview,
};
use super::{FreeformQuadballDialog, format_quadball_faces, parse_quadball_faces};
use crate::declarative::view_models::feature::{
    DEFAULT_QUADBALL_FACES, MAX_QUADBALL_FACES, MIN_QUADBALL_FACES,
};
use crate::feature_properties::freeform::{draw_failed_preview, draw_length_row};
use crate::widget_abi;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

const LABEL_COL_WIDTH: f32 = 84.0;

impl FreeformQuadballDialog {
    pub(super) fn draw_controls(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let (clicked_plane, clicked_center) = self.placement.draw(
            ui,
            "ff-qb",
            self.pick_target == GuiFreeformQuadballPickTarget::Plane,
            self.pick_target == GuiFreeformQuadballPickTarget::Center,
        );
        if clicked_plane {
            self.pick_target = GuiFreeformQuadballPickTarget::Plane;
            actions.push(GuiShellAction::FreeformQuadball(
                GuiFreeformQuadballAction::SetPickTarget(GuiFreeformQuadballPickTarget::Plane),
            ));
        }
        if clicked_center {
            self.pick_target = GuiFreeformQuadballPickTarget::Center;
            actions.push(GuiShellAction::FreeformQuadball(
                GuiFreeformQuadballAction::SetPickTarget(GuiFreeformQuadballPickTarget::Center),
            ));
        }
        draw_length_row(
            ui,
            "Radius",
            "##ff-qb-radius",
            &mut self.radius_text,
            LABEL_COL_WIDTH,
        );
        draw_faces_row(ui, &mut self.faces_text);
        ui.text("Symmetry");
        ui.checkbox("X##ff-qb-sym-x", &mut self.symmetry_x);
        ui.same_line_with_spacing(0.0, 12.0);
        ui.checkbox("Y##ff-qb-sym-y", &mut self.symmetry_y);
        ui.same_line_with_spacing(0.0, 12.0);
        ui.checkbox("Z##ff-qb-sym-z", &mut self.symmetry_z);
        let failed = state
            .freeform_quadball_preview
            .as_ref()
            .and_then(|p| match &p.result {
                GuiFreeformQuadballPreview::Failed(msg) => Some(msg.as_str()),
                _ => None,
            });
        draw_failed_preview(ui, failed);
    }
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
