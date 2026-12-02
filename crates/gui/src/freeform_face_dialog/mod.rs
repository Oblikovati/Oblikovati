// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Part Freeform Face (#3918).
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;
pub use types::{GuiFreeformFaceAction, GuiFreeformFaceMode, GuiFreeformFaceSides};

#[derive(Default)]
pub(crate) struct FreeformFaceDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    mode: GuiFreeformFaceMode,
    sides: GuiFreeformFaceSides,
    presets_shown: bool,
}

impl crate::dockable_window::DockableWindow for FreeformFaceDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(FreeformFaceDialog, "Face");

impl FreeformFaceDialog {
    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        self.document?;
        Some(self.mode.status_prompt())
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState) {
        if state.document.is_none()
            || !matches!(
                state.authoring,
                GuiAuthoringContext::Part | GuiAuthoringContext::Freeform
            )
        {
            return;
        }
        self.document = state.document;
        self.mode = GuiFreeformFaceMode::Simple;
        self.sides = GuiFreeformFaceSides::Four;
        self.dock.set_open(true);
    }

    fn draw_mode_section(&mut self, ui: &Ui) {
        ui.text(format!("Mode: {}", self.mode.label()));
        crate::feature_properties::feature_controls::draw_two_way_toggle(
            ui,
            &mut self.mode,
            ("Simple##ff-face-mode-simple", GuiFreeformFaceMode::Simple),
            ("Edge##ff-face-mode-edge", GuiFreeformFaceMode::Edge),
        );
    }

    fn draw_sides_section(&mut self, ui: &Ui) {
        ui.text(format!("Sides: {}", self.sides.label()));
        crate::feature_properties::feature_controls::draw_two_way_toggle(
            ui,
            &mut self.sides,
            ("Four##ff-face-sides-four", GuiFreeformFaceSides::Four),
            (
                "Multiple##ff-face-sides-multiple",
                GuiFreeformFaceSides::Multiple,
            ),
        );
    }

    fn draw_footer(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        ui.separator();
        let avail = ui.content_region_avail()[0].max(80.0);
        if widget_abi::button(ui, "Done", [avail, 24.0]) {
            self.close(actions);
        }
    }
}

crate::feature_properties::part_dialog_macros::impl_part_close!(
    FreeformFaceDialog,
    GuiShellAction::FreeformFace(GuiFreeformFaceAction::Clear)
);

crate::feature_properties::part_dialog_macros::impl_part_panel!(
    FreeformFaceDialog,
    |this, ui, state, ctx, actions| {
        let (area, icons) = ctx;
        if this.document != state.document
            || !matches!(
                state.authoring,
                GuiAuthoringContext::Part | GuiAuthoringContext::Freeform
            )
        {
            this.close(actions);
            return;
        }
        let height = 224.0_f32.min((area.bottom - area.top) - 12.0).max(180.0);
        widget_abi::fit_viewport_properties(ui, "Face", area, [264.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        FreeformFaceDialog::dockable_window(ui, "Face", &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                "Face",
                "##freeform-face-adv",
                &mut this.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            this.draw_mode_section(ui);
            this.draw_sides_section(ui);
            this.draw_footer(ui, actions);
        });
        if !open {
            this.close(actions);
        }
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    fn part_state() -> GuiCommandState {
        GuiCommandState {
            document: Some(1),
            authoring: GuiAuthoringContext::Part,
            certified_part_feature_available: true,
            ..Default::default()
        }
    }

    #[test]
    fn opens_with_simple_mode_four_sides_and_updates_status_prompt() {
        let mut dialog = FreeformFaceDialog::default();
        assert_eq!(dialog.status_prompt(), None);

        let state = part_state();
        dialog.open(&state);
        assert_eq!(dialog.mode, GuiFreeformFaceMode::Simple);
        assert_eq!(dialog.sides, GuiFreeformFaceSides::Four);
        assert_eq!(
            dialog.status_prompt(),
            Some("Select face corners on a plane or existing vertices")
        );

        dialog.mode = GuiFreeformFaceMode::Edge;
        dialog.sides = GuiFreeformFaceSides::Multiple;
        assert_eq!(
            dialog.status_prompt(),
            Some("Select an edge and the last face corners")
        );

        let mut actions = Vec::new();
        dialog.close(&mut actions);
        assert_eq!(dialog.status_prompt(), None);
        assert_eq!(
            actions,
            vec![GuiShellAction::FreeformFace(GuiFreeformFaceAction::Clear)]
        );
    }

    #[test]
    fn action_enablement_requires_part_or_freeform_document() {
        let mut state = part_state();
        assert!(GuiFreeformFaceAction::Open.enabled(&state));
        state.authoring = GuiAuthoringContext::Freeform;
        assert!(GuiFreeformFaceAction::Open.enabled(&state));
        state.authoring = GuiAuthoringContext::Sketch;
        assert!(!GuiFreeformFaceAction::Open.enabled(&state));
        assert!(GuiFreeformFaceAction::Clear.enabled(&state));
    }
}
