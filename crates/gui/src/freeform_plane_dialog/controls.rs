// SPDX-License-Identifier: GPL-2.0-only
//! Controls for the dockable Freeform Plane dialog: Placement, Size, Faces, Symmetry, and OK/Cancel (#3918).
use super::FreeformPlaneDialog;
use super::types::{GuiFreeformPlaneAction, GuiFreeformPlanePickTarget, GuiFreeformPlanePreview};
use crate::declarative::view_models::feature::MAX_BOX_FACES;
use crate::feature_properties::freeform::{
    FREEFORM_LABEL_COL_WIDTH, draw_count_row, draw_failed_preview, draw_length_row,
};
use crate::freeform_box_dialog::parse_faces_count;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

impl FreeformPlaneDialog {
    pub(super) fn draw_controls(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let (clicked_plane, clicked_center) = self.placement.draw(
            ui,
            "ff-plane",
            self.pick_target == GuiFreeformPlanePickTarget::Plane,
            self.pick_target == GuiFreeformPlanePickTarget::Center,
        );
        if clicked_plane {
            self.pick_target = GuiFreeformPlanePickTarget::Plane;
            actions.push(GuiShellAction::FreeformPlane(
                GuiFreeformPlaneAction::SetPickTarget(GuiFreeformPlanePickTarget::Plane),
            ));
        }
        if clicked_center {
            self.pick_target = GuiFreeformPlanePickTarget::Center;
            actions.push(GuiShellAction::FreeformPlane(
                GuiFreeformPlaneAction::SetPickTarget(GuiFreeformPlanePickTarget::Center),
            ));
        }
        draw_length_row(
            ui,
            "Length",
            "##ff-plane-length",
            &mut self.length_text,
            FREEFORM_LABEL_COL_WIDTH,
        );
        draw_length_row(
            ui,
            "Width",
            "##ff-plane-width",
            &mut self.width_text,
            FREEFORM_LABEL_COL_WIDTH,
        );
        for (label, id, value) in [
            (
                "Length Faces",
                "##ff-plane-l-faces",
                &mut self.length_faces_text,
            ),
            (
                "Width Faces",
                "##ff-plane-w-faces",
                &mut self.width_faces_text,
            ),
        ] {
            let parsed = parse_faces_count(value);
            draw_count_row(
                ui,
                label,
                id,
                value,
                parsed,
                (2, 1, MAX_BOX_FACES),
                FREEFORM_LABEL_COL_WIDTH,
            );
        }
        ui.checkbox("Length Symmetry", &mut self.symmetry_length);
        ui.same_line_with_spacing(0.0, 6.0);
        ui.checkbox("Width Symmetry", &mut self.symmetry_width);
        let failed = state
            .freeform_plane_preview
            .as_ref()
            .and_then(|p| match &p.result {
                GuiFreeformPlanePreview::Failed(msg) => Some(msg.as_str()),
                _ => None,
            });
        draw_failed_preview(ui, failed);
    }
}
