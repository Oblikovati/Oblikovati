// SPDX-License-Identifier: GPL-2.0-only
//! Controls for the dockable Freeform Torus dialog: Placement, Size, Faces, Symmetry, and OK/Cancel (#3918).
use super::types::{GuiFreeformTorusAction, GuiFreeformTorusPreview};
use super::{FreeformTorusDialog, parse_torus_faces_count};
use crate::declarative::view_models::feature::{MAX_TORUS_FACES, MIN_TORUS_FACES};
use crate::feature_properties::freeform::{
    FREEFORM_LABEL_COL_WIDTH, draw_count_row, draw_failed_preview, draw_length_row,
    draw_xyz_symmetry,
};
use crate::{GuiCommandState, GuiFreeformBoxPickTarget, GuiShellAction};
use imgui::Ui;

impl FreeformTorusDialog {
    pub(super) fn draw_controls(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let (clicked_plane, clicked_center) = self.placement.draw(
            ui,
            "ff-torus",
            self.pick_target == GuiFreeformBoxPickTarget::Plane,
            self.pick_target == GuiFreeformBoxPickTarget::Center,
        );
        if clicked_plane {
            self.pick_target = GuiFreeformBoxPickTarget::Plane;
            actions.push(GuiShellAction::FreeformTorus(
                GuiFreeformTorusAction::SetPickTarget(GuiFreeformBoxPickTarget::Plane),
            ));
        }
        if clicked_center {
            self.pick_target = GuiFreeformBoxPickTarget::Center;
            actions.push(GuiShellAction::FreeformTorus(
                GuiFreeformTorusAction::SetPickTarget(GuiFreeformBoxPickTarget::Center),
            ));
        }
        draw_length_row(
            ui,
            "Radius",
            "##ff-torus-radius",
            &mut self.radius_text,
            FREEFORM_LABEL_COL_WIDTH,
        );
        draw_length_row(
            ui,
            "Ring",
            "##ff-torus-ring",
            &mut self.ring_text,
            FREEFORM_LABEL_COL_WIDTH,
        );
        for (label, id, value, fallback) in [
            (
                "Radius Faces",
                "##ff-torus-r-faces",
                &mut self.radius_faces_text,
                8,
            ),
            (
                "Ring Faces",
                "##ff-torus-ring-faces",
                &mut self.ring_faces_text,
                4,
            ),
        ] {
            let parsed = parse_torus_faces_count(value);
            draw_count_row(
                ui,
                label,
                id,
                value,
                parsed,
                (fallback, MIN_TORUS_FACES, MAX_TORUS_FACES),
                FREEFORM_LABEL_COL_WIDTH,
            );
        }
        draw_xyz_symmetry(
            ui,
            &mut self.symmetry_x,
            &mut self.symmetry_y,
            &mut self.symmetry_z,
        );
        let failed = state
            .freeform_torus_preview
            .as_ref()
            .and_then(|p| match &p.result {
                GuiFreeformTorusPreview::Failed(msg) => Some(msg.as_str()),
                _ => None,
            });
        draw_failed_preview(ui, failed);
    }
}
