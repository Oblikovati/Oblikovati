// SPDX-License-Identifier: GPL-2.0-only
//! Location, Specification, Direction, and Footer controls for Part Modify Thread (#3918).
use super::ThreadDialog;
use super::catalog::{
    THREAD_TYPES, classes_for, designations_for, format_mm_3dp, on_size_changed,
    on_thread_type_changed, sizes_for_type, validate_fields,
};
use super::types::{GuiThreadAction, GuiThreadPreview};
use crate::declarative::view_models::feature::ThreadHandedness;
use crate::feature_properties::draw_pick_pill;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

impl ThreadDialog {
    pub(super) fn draw_location_section(&mut self, ui: &Ui, local_error: Option<&str>) -> bool {
        if !ui.collapsing_header("Input Geometry", imgui::TreeNodeFlags::DEFAULT_OPEN) {
            return false;
        }
        let mut enter_commit = false;
        ui.text("Location");
        let has_face = self.face.is_some();
        crate::theme::property_label(ui, "Face");
        draw_pick_pill(
            ui,
            if has_face { "1 Surface" } else { "Select Face" },
            has_face,
        );

        let was_full = self.full_depth;
        if ui.checkbox("Full Depth", &mut self.full_depth)
            && self.full_depth
            && !was_full
            && self.measured_depth_mm > 0.0
        {
            self.depth = format_mm_3dp(self.measured_depth_mm);
        }

        let bad_depth = local_error.is_some_and(|e| e.contains("Depth"));
        if self.full_depth {
            let mut shown = if self.measured_depth_mm > 0.0 {
                format_mm_3dp(self.measured_depth_mm)
            } else {
                self.depth.clone()
            };
            let _disabled = ui.begin_disabled(true);
            numeric_row(ui, "Depth", &mut shown, false);
        } else {
            enter_commit |= numeric_row(ui, "Depth", &mut self.depth, bad_depth);
            let bad_offset = local_error.is_some_and(|e| e.contains("Offset"));
            enter_commit |= numeric_row(ui, "Offset", &mut self.offset, bad_offset);
        }

        ui.checkbox("Display thread in model", &mut self.display_in_model);
        enter_commit
    }

    pub(super) fn draw_specification_section(&mut self, ui: &Ui) {
        ui.separator();
        ui.text("Specification");
        let internal = self.face_internal;

        if draw_combo_row(
            ui,
            "Thread Type",
            "##thread-type",
            &mut self.spec.thread_type,
            THREAD_TYPES,
        ) {
            on_thread_type_changed(&mut self.spec, internal);
        }

        let sizes = sizes_for_type(&self.spec.thread_type);
        if draw_combo_row(ui, "Size", "##thread-size", &mut self.spec.size, sizes) {
            on_size_changed(&mut self.spec, internal);
        }

        let designations = designations_for(&self.spec.thread_type, &self.spec.size);
        draw_combo_row(
            ui,
            "Designation",
            "##thread-designation",
            &mut self.spec.designation,
            designations,
        );

        let classes = classes_for(&self.spec.thread_type, internal);
        draw_combo_row(ui, "Class", "##thread-class", &mut self.spec.class, classes);

        crate::theme::property_label(ui, "Direction");
        let half = ((ui.content_region_avail()[0] - 4.0) * 0.5).max(40.0);
        if toggle_button(
            ui,
            "Right Hand",
            self.spec.handedness == ThreadHandedness::RightHand,
            [half, 20.0],
        ) {
            self.spec.handedness = ThreadHandedness::RightHand;
        }
        ui.same_line_with_spacing(0.0, 4.0);
        if toggle_button(
            ui,
            "Left Hand",
            self.spec.handedness == ThreadHandedness::LeftHand,
            [half, 20.0],
        ) {
            self.spec.handedness = ThreadHandedness::LeftHand;
        }
    }

    pub(super) fn draw_footer_controls(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        enter_commit: bool,
        popup_active: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let local_ok = validate_fields(self.full_depth, &self.depth, &self.offset).is_none();
        let req = self.request(state);
        let preview_result = req.as_ref().and_then(|current| {
            state
                .thread_preview
                .as_ref()
                .filter(|preview| preview.request == *current)
                .map(|preview| &preview.result)
        });
        let can_commit = local_ok
            && req.as_ref().is_some_and(|current| {
                GuiShellAction::Thread(GuiThreadAction::Commit(Box::new(current.clone())))
                    .dispatchable(state)
            });
        let failed_message = match preview_result {
            Some(GuiThreadPreview::Failed(message)) if local_ok && self.face.is_some() => {
                Some(message.clone())
            }
            _ => None,
        };
        let escape_blocked = popup_active || self.modals.any_active();
        if crate::feature_properties::feature_controls::handle_commit_footer(
            ui,
            can_commit.then_some(req).flatten(),
            failed_message,
            &mut self.submitted,
            &mut self.reopen_after_commit,
            |msg| self.modals.show_edit_failed(msg),
            (enter_commit, escape_blocked, "+"),
            actions,
            |current| GuiShellAction::Thread(GuiThreadAction::Commit(Box::new(current))),
        ) {
            self.close(actions);
        }
    }
}

use crate::feature_properties::feature_controls::{draw_combo_row, numeric_row};

fn toggle_button(ui: &Ui, label: &str, selected: bool, size: [f32; 2]) -> bool {
    crate::feature_properties::feature_controls::toggle_button(ui, label, selected, false, size)
}
