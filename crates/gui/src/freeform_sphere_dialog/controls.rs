// SPDX-License-Identifier: GPL-2.0-only
//! Controls for the dockable Freeform Sphere dialog: Placement, Radius, Longitude/Latitude, Symmetry, and OK/Cancel (#3918).
use super::types::{
    GuiFreeformSphereAction, GuiFreeformSpherePickTarget, GuiFreeformSpherePreview,
};
use super::{FreeformSphereDialog, parse_subdivision_count};
use crate::declarative::view_models::feature::MAX_SPHERE_SUBDIVISIONS;
use crate::feature_properties::freeform::{
    FREEFORM_LABEL_COL_WIDTH, draw_count_row, draw_failed_preview, draw_length_row,
    draw_xyz_symmetry,
};
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

impl FreeformSphereDialog {
    pub(super) fn draw_controls(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let (clicked_plane, clicked_center) = self.placement.draw(
            ui,
            "ff-sphere",
            self.pick_target == GuiFreeformSpherePickTarget::Plane,
            self.pick_target == GuiFreeformSpherePickTarget::Center,
        );
        if clicked_plane {
            self.pick_target = GuiFreeformSpherePickTarget::Plane;
            actions.push(GuiShellAction::FreeformSphere(
                GuiFreeformSphereAction::SetPickTarget(GuiFreeformSpherePickTarget::Plane),
            ));
        }
        if clicked_center {
            self.pick_target = GuiFreeformSpherePickTarget::Center;
            actions.push(GuiShellAction::FreeformSphere(
                GuiFreeformSphereAction::SetPickTarget(GuiFreeformSpherePickTarget::Center),
            ));
        }
        draw_length_row(
            ui,
            "Radius",
            "##ff-sphere-radius",
            &mut self.radius_text,
            FREEFORM_LABEL_COL_WIDTH,
        );
        for (label, id, value) in [
            ("Longitude", "##ff-sphere-lon", &mut self.longitude_text),
            ("Latitude", "##ff-sphere-lat", &mut self.latitude_text),
        ] {
            let parsed = parse_subdivision_count(value);
            draw_count_row(
                ui,
                label,
                id,
                value,
                parsed,
                (4, 1, MAX_SPHERE_SUBDIVISIONS),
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
            .freeform_sphere_preview
            .as_ref()
            .and_then(|p| match &p.result {
                GuiFreeformSpherePreview::Failed(msg) => Some(msg.as_str()),
                _ => None,
            });
        draw_failed_preview(ui, failed);
    }
}
