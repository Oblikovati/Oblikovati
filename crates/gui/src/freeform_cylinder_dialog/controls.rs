// SPDX-License-Identifier: GPL-2.0-only
//! Controls for the dockable Freeform Cylinder dialog: Placement, Size, Faces, Direction, Capped, Symmetry, and OK/Cancel (#3918).
use super::types::{
    GuiFreeformCylinderAction, GuiFreeformCylinderPickTarget, GuiFreeformCylinderPreview,
};
use super::{FreeformCylinderDialog, parse_cylinder_faces};
use crate::declarative::view_models::feature::{
    FreeformCylinderDirection, MAX_CYLINDER_FACES, MIN_CYLINDER_DIAMETER_FACES,
};
use crate::feature_properties::freeform::{
    FREEFORM_LABEL_COL_WIDTH, draw_count_row, draw_failed_preview, draw_length_row,
    draw_two_way_toggle, draw_xyz_symmetry,
};
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

impl FreeformCylinderDialog {
    pub(super) fn draw_controls(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let (clicked_plane, clicked_center) = self.placement.draw(
            ui,
            "ff-cyl",
            self.pick_target == GuiFreeformCylinderPickTarget::Plane,
            self.pick_target == GuiFreeformCylinderPickTarget::Center,
        );
        if clicked_plane {
            self.pick_target = GuiFreeformCylinderPickTarget::Plane;
            actions.push(GuiShellAction::FreeformCylinder(
                GuiFreeformCylinderAction::SetPickTarget(GuiFreeformCylinderPickTarget::Plane),
            ));
        }
        if clicked_center {
            self.pick_target = GuiFreeformCylinderPickTarget::Center;
            actions.push(GuiShellAction::FreeformCylinder(
                GuiFreeformCylinderAction::SetPickTarget(GuiFreeformCylinderPickTarget::Center),
            ));
        }
        draw_length_row(
            ui,
            "Radius",
            "##ff-cyl-radius",
            &mut self.radius_text,
            FREEFORM_LABEL_COL_WIDTH,
        );
        draw_length_row(
            ui,
            "Height",
            "##ff-cyl-height",
            &mut self.height_text,
            FREEFORM_LABEL_COL_WIDTH,
        );
        let d_parsed = parse_cylinder_faces(&self.diameter_faces_text, MIN_CYLINDER_DIAMETER_FACES);
        draw_count_row(
            ui,
            "Diameter Faces",
            "##ff-cyl-d-faces",
            &mut self.diameter_faces_text,
            d_parsed,
            (
                MIN_CYLINDER_DIAMETER_FACES,
                MIN_CYLINDER_DIAMETER_FACES,
                MAX_CYLINDER_FACES,
            ),
            FREEFORM_LABEL_COL_WIDTH,
        );
        let h_parsed = parse_cylinder_faces(&self.height_faces_text, 1);
        draw_count_row(
            ui,
            "Height Faces",
            "##ff-cyl-h-faces",
            &mut self.height_faces_text,
            h_parsed,
            (1, 1, MAX_CYLINDER_FACES),
            FREEFORM_LABEL_COL_WIDTH,
        );
        let (dir1, dir2) = draw_two_way_toggle(
            ui,
            (
                "Direction 1##ff-cyl-dir-1",
                self.direction == FreeformCylinderDirection::OneSide,
            ),
            (
                "Direction 2##ff-cyl-dir-2",
                self.direction == FreeformCylinderDirection::Symmetric,
            ),
        );
        if dir1 {
            self.direction = FreeformCylinderDirection::OneSide;
        }
        if dir2 {
            self.direction = FreeformCylinderDirection::Symmetric;
        }
        ui.checkbox("Capped", &mut self.capped);
        draw_xyz_symmetry(
            ui,
            &mut self.symmetry_x,
            &mut self.symmetry_y,
            &mut self.symmetry_z,
        );
        let failed = state
            .freeform_cylinder_preview
            .as_ref()
            .and_then(|p| match &p.result {
                GuiFreeformCylinderPreview::Failed(msg) => Some(msg.as_str()),
                _ => None,
            });
        draw_failed_preview(ui, failed);
    }
}
