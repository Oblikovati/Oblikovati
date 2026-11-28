// SPDX-License-Identifier: GPL-2.0-only
//! Controls for the dockable Freeform Cylinder dialog: Placement, Size, Faces, Direction, Capped, Symmetry, and OK/Cancel (#3918).
use super::types::{
    GuiFreeformCylinderAction, GuiFreeformCylinderPickTarget, GuiFreeformCylinderPreview,
    GuiFreeformCylinderRequest,
};
use super::{FreeformCylinderDialog, parse_cylinder_faces};
use crate::freeform_box_dialog::parse_length_cm;
use crate::widget_abi;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::feature::freeform::{
    FreeformCylinderDirection, MAX_CYLINDER_FACES, MIN_CYLINDER_DIAMETER_FACES,
};

const LABEL_COL_WIDTH: f32 = 96.0;

impl FreeformCylinderDialog {
    pub(super) fn draw_body(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.draw_placement_section(ui, actions);
        self.draw_size_section(ui);
        self.draw_faces_section(ui);
        self.draw_direction_section(ui);
        ui.checkbox("Capped", &mut self.capped);
        self.draw_symmetry_section(ui);
        if let Some(preview) = &state.freeform_cylinder_preview
            && let GuiFreeformCylinderPreview::Failed(msg) = &preview.result
        {
            ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {msg}"));
        }
    }

    fn draw_placement_section(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        let avail = ui.content_region_avail()[0].max(120.0);
        let half = ((avail - 4.0) * 0.5).floor().max(56.0);
        let plane_label = if self.plane.is_some() {
            format!("{}##ff-cyl-plane", self.plane_label)
        } else {
            "Select Plane##ff-cyl-plane".to_string()
        };
        if selector_pill(
            ui,
            &plane_label,
            self.plane.is_some(),
            self.pick_target == GuiFreeformCylinderPickTarget::Plane,
            [half, 22.0],
        ) {
            self.pick_target = GuiFreeformCylinderPickTarget::Plane;
            widget_abi::release_keyboard_focus(ui);
            actions.push(GuiShellAction::FreeformCylinder(
                GuiFreeformCylinderAction::SetPickTarget(GuiFreeformCylinderPickTarget::Plane),
            ));
        }
        ui.same_line_with_spacing(0.0, 4.0);
        let center_label = if self.center_cm.is_some() {
            "Center Set##ff-cyl-center"
        } else {
            "Select Center##ff-cyl-center"
        };
        if selector_pill(
            ui,
            center_label,
            self.center_cm.is_some(),
            self.pick_target == GuiFreeformCylinderPickTarget::Center,
            [half, 22.0],
        ) {
            self.pick_target = GuiFreeformCylinderPickTarget::Center;
            widget_abi::release_keyboard_focus(ui);
            actions.push(GuiShellAction::FreeformCylinder(
                GuiFreeformCylinderAction::SetPickTarget(GuiFreeformCylinderPickTarget::Center),
            ));
        }
    }

    fn draw_size_section(&mut self, ui: &Ui) {
        draw_length_row(ui, "Radius", "##ff-cyl-radius", &mut self.radius_text);
        draw_length_row(ui, "Height", "##ff-cyl-height", &mut self.height_text);
    }

    fn draw_faces_section(&mut self, ui: &Ui) {
        draw_faces_row(
            ui,
            "Diameter Faces",
            "##ff-cyl-d-faces",
            &mut self.diameter_faces_text,
            MIN_CYLINDER_DIAMETER_FACES,
        );
        draw_faces_row(
            ui,
            "Height Faces",
            "##ff-cyl-h-faces",
            &mut self.height_faces_text,
            1,
        );
    }

    fn draw_direction_section(&mut self, ui: &Ui) {
        let avail = ui.content_region_avail()[0].max(120.0);
        let btn_w = ((avail - 4.0) * 0.5).floor().max(56.0);
        if toggle_button(
            ui,
            "Direction 1##ff-cyl-dir-1",
            self.direction == FreeformCylinderDirection::OneSide,
            [btn_w, 22.0],
        ) {
            self.direction = FreeformCylinderDirection::OneSide;
        }
        ui.same_line_with_spacing(0.0, 4.0);
        if toggle_button(
            ui,
            "Direction 2##ff-cyl-dir-2",
            self.direction == FreeformCylinderDirection::Symmetric,
            [btn_w, 22.0],
        ) {
            self.direction = FreeformCylinderDirection::Symmetric;
        }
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
        request: Option<&GuiFreeformCylinderRequest>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        ui.separator();
        let ready = request.is_some_and(|req| {
            state
                .freeform_cylinder_preview
                .as_ref()
                .is_some_and(|preview| {
                    preview.request == *req
                        && matches!(preview.result, GuiFreeformCylinderPreview::Ready)
                })
        });
        let avail = ui.content_region_avail()[0].max(120.0);
        let btn_w = ((avail - 6.0) * 0.5).floor().max(56.0);
        {
            let _disabled = ui.begin_disabled(!ready);
            if widget_abi::button(ui, "OK", [btn_w, 24.0])
                && let Some(req) = request.cloned()
            {
                actions.push(GuiShellAction::FreeformCylinder(
                    GuiFreeformCylinderAction::Commit(Box::new(req)),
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

fn draw_faces_row(ui: &Ui, label: &str, id: &str, value: &mut String, min: u32) {
    let parsed = parse_cylinder_faces(value, min);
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
        let next = parsed.unwrap_or(min).saturating_sub(1).max(min);
        *value = next.to_string();
    }
    ui.same_line_with_spacing(0.0, 4.0);
    if widget_abi::button(ui, &format!("+{id}-inc"), [step_w, 22.0]) {
        let next = (parsed.unwrap_or(min) + 1).min(MAX_CYLINDER_FACES);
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

fn toggle_button(ui: &Ui, label: &str, selected: bool, size: [f32; 2]) -> bool {
    let color = if selected {
        ui.style_color(imgui::StyleColor::ButtonActive)
    } else {
        ui.style_color(imgui::StyleColor::Button)
    };
    let _c = widget_abi::push_style_color(ui, imgui::StyleColor::Button, color);
    widget_abi::button(ui, label, size)
}
