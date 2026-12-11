// SPDX-License-Identifier: GPL-2.0-only
//! Controls for the dockable Freeform Box dialog: Placement, Size, Faces, Direction, Symmetry, and OK/Cancel (#3918).
use super::types::{GuiFreeformBoxAction, GuiFreeformBoxPickTarget, GuiFreeformBoxPreview};
use super::{FreeformBoxDialog, parse_faces_count};
use crate::declarative::view_models::feature::{FreeformBoxDirection, MAX_BOX_FACES};
use crate::feature_properties::freeform::{
    FREEFORM_LABEL_COL_WIDTH, draw_count_row, draw_failed_preview, draw_length_row,
    draw_two_way_toggle,
};
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

impl FreeformBoxDialog {
    pub(super) fn draw_controls(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let (clicked_plane, clicked_center) = self.placement.draw(
            ui,
            "ff-box",
            self.pick_target == GuiFreeformBoxPickTarget::Plane,
            self.pick_target == GuiFreeformBoxPickTarget::Center,
        );
        if clicked_plane {
            self.pick_target = GuiFreeformBoxPickTarget::Plane;
            actions.push(GuiShellAction::FreeformBox(
                GuiFreeformBoxAction::SetPickTarget(GuiFreeformBoxPickTarget::Plane),
            ));
        }
        if clicked_center {
            self.pick_target = GuiFreeformBoxPickTarget::Center;
            actions.push(GuiShellAction::FreeformBox(
                GuiFreeformBoxAction::SetPickTarget(GuiFreeformBoxPickTarget::Center),
            ));
        }
        for (label, id, value) in [
            ("Length", "##ff-box-length", &mut self.length_text),
            ("Width", "##ff-box-width", &mut self.width_text),
            ("Height", "##ff-box-height", &mut self.height_text),
        ] {
            draw_length_row(ui, label, id, value, FREEFORM_LABEL_COL_WIDTH);
        }
        for (label, id, value) in [
            (
                "Length Faces",
                "##ff-box-l-faces",
                &mut self.length_faces_text,
            ),
            (
                "Width Faces",
                "##ff-box-w-faces",
                &mut self.width_faces_text,
            ),
            (
                "Height Faces",
                "##ff-box-h-faces",
                &mut self.height_faces_text,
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
        let (one_side, symmetric) = draw_two_way_toggle(
            ui,
            (
                "One Side##ff-box-dir-one",
                self.direction == FreeformBoxDirection::OneSide,
            ),
            (
                "Symmetric##ff-box-dir-sym",
                self.direction == FreeformBoxDirection::Symmetric,
            ),
        );
        if one_side {
            self.direction = FreeformBoxDirection::OneSide;
        }
        if symmetric {
            self.direction = FreeformBoxDirection::Symmetric;
        }
        ui.checkbox("Length Symmetry", &mut self.symmetry_length);
        ui.same_line_with_spacing(0.0, 6.0);
        ui.checkbox("Width Symmetry", &mut self.symmetry_width);
        ui.checkbox("Height Symmetry", &mut self.symmetry_height);
        let failed = state
            .freeform_box_preview
            .as_ref()
            .and_then(|p| match &p.result {
                GuiFreeformBoxPreview::Failed(msg) => Some(msg.as_str()),
                _ => None,
            });
        draw_failed_preview(ui, failed);
    }
}
