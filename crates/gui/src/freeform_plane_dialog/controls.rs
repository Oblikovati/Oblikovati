// SPDX-License-Identifier: GPL-2.0-only
//! Controls for the dockable Freeform Plane dialog: Placement, Size, Faces, Symmetry, and OK/Cancel (#3918).
use super::FreeformPlaneDialog;
use super::types::{
    GuiFreeformPlaneAction, GuiFreeformPlanePickTarget, GuiFreeformPlanePreview,
    GuiFreeformPlaneRequest,
};
use crate::freeform_box_dialog::{parse_faces_count, parse_length_cm};
use crate::widget_abi;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::feature::freeform::MAX_BOX_FACES;

const LABEL_COL_WIDTH: f32 = 96.0;

impl FreeformPlaneDialog {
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
        if let Some(preview) = &state.freeform_plane_preview
            && let GuiFreeformPlanePreview::Failed(msg) = &preview.result
        {
            ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {msg}"));
        }
    }

    fn draw_placement_section(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        let avail = ui.content_region_avail()[0].max(120.0);
        let half = ((avail - 4.0) * 0.5).floor().max(56.0);
        let plane_label = if self.plane.is_some() {
            format!("{}##ff-plane-plane", self.plane_label)
        } else {
            "Select Plane##ff-plane-plane".to_string()
        };
        if selector_pill(
            ui,
            &plane_label,
            self.plane.is_some(),
            self.pick_target == GuiFreeformPlanePickTarget::Plane,
            [half, 22.0],
        ) {
            self.pick_target = GuiFreeformPlanePickTarget::Plane;
            widget_abi::release_keyboard_focus(ui);
            actions.push(GuiShellAction::FreeformPlane(
                GuiFreeformPlaneAction::SetPickTarget(GuiFreeformPlanePickTarget::Plane),
            ));
        }
        ui.same_line_with_spacing(0.0, 4.0);
        let center_label = if self.center_cm.is_some() {
            "Center Set##ff-plane-center"
        } else {
            "Select Center##ff-plane-center"
        };
        if selector_pill(
            ui,
            center_label,
            self.center_cm.is_some(),
            self.pick_target == GuiFreeformPlanePickTarget::Center,
            [half, 22.0],
        ) {
            self.pick_target = GuiFreeformPlanePickTarget::Center;
            widget_abi::release_keyboard_focus(ui);
            actions.push(GuiShellAction::FreeformPlane(
                GuiFreeformPlaneAction::SetPickTarget(GuiFreeformPlanePickTarget::Center),
            ));
        }
    }

    fn draw_size_section(&mut self, ui: &Ui) {
        draw_length_row(ui, "Length", "##ff-plane-length", &mut self.length_text);
        draw_length_row(ui, "Width", "##ff-plane-width", &mut self.width_text);
    }

    fn draw_faces_section(&mut self, ui: &Ui) {
        draw_faces_row(
            ui,
            "Length Faces",
            "##ff-plane-l-faces",
            &mut self.length_faces_text,
        );
        draw_faces_row(
            ui,
            "Width Faces",
            "##ff-plane-w-faces",
            &mut self.width_faces_text,
        );
    }

    fn draw_symmetry_section(&mut self, ui: &Ui) {
        ui.checkbox("Length Symmetry", &mut self.symmetry_length);
        ui.same_line_with_spacing(0.0, 6.0);
        ui.checkbox("Width Symmetry", &mut self.symmetry_width);
    }

    pub(super) fn draw_footer(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        request: Option<&GuiFreeformPlaneRequest>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        ui.separator();
        let ready = request.is_some_and(|req| {
            state
                .freeform_plane_preview
                .as_ref()
                .is_some_and(|preview| {
                    preview.request == *req
                        && matches!(preview.result, GuiFreeformPlanePreview::Ready)
                })
        });
        let avail = ui.content_region_avail()[0].max(120.0);
        let btn_w = ((avail - 6.0) * 0.5).floor().max(56.0);
        {
            let _disabled = ui.begin_disabled(!ready);
            if widget_abi::button(ui, "OK", [btn_w, 24.0])
                && let Some(req) = request.cloned()
            {
                actions.push(GuiShellAction::FreeformPlane(
                    GuiFreeformPlaneAction::Commit(Box::new(req)),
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

fn draw_faces_row(ui: &Ui, label: &str, id: &str, value: &mut String) {
    let parsed = parse_faces_count(value);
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
        let next = parsed.unwrap_or(2).saturating_sub(1).max(1);
        *value = next.to_string();
    }
    ui.same_line_with_spacing(0.0, 4.0);
    if widget_abi::button(ui, &format!("+{id}-inc"), [step_w, 22.0]) {
        let next = (parsed.unwrap_or(2) + 1).min(MAX_BOX_FACES);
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

/// Draw the Create Freeform / Freeform Create ribbon panel commands (`Box`, `Plane`).
pub(crate) fn draw_freeform_panel(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let (position, size) = icons.appearance.cell(0);
    icons.cursor(ui, origin, position);
    icons.command_button(
        ui,
        "Box",
        GuiShellAction::FreeformBox(crate::GuiFreeformBoxAction::Open),
        state,
        size,
        actions,
    );
    let (position, size) = icons.appearance.cell(1);
    icons.cursor(ui, origin, position);
    icons.command_button(
        ui,
        "Plane",
        GuiShellAction::FreeformPlane(GuiFreeformPlaneAction::Open),
        state,
        size,
        actions,
    );
}
