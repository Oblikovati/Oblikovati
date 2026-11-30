// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Part Freeform Face (#3918).
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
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

impl DockableWindow for FreeformFaceDialog {}

impl FreeformFaceDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Face", &self.dock)
    }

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

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            actions.push(GuiShellAction::FreeformFace(GuiFreeformFaceAction::Clear));
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        (area, icons): (
            crate::application::document_creation::workspaces::WorkspaceArea,
            &GuiRibbonIcons,
        ),
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.document.is_none() {
            return;
        }
        if self.document != state.document
            || !matches!(
                state.authoring,
                GuiAuthoringContext::Part | GuiAuthoringContext::Freeform
            )
        {
            self.close(actions);
            return;
        }
        let height = 224.0_f32.min((area.bottom - area.top) - 12.0).max(180.0);
        widget_abi::fit_viewport_properties(ui, "Face", area, [264.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, "Face", &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                "Face",
                "##freeform-face-adv",
                &mut self.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            self.draw_mode_section(ui);
            self.draw_sides_section(ui);
            self.draw_footer(ui, actions);
        });
        if !open {
            self.close(actions);
        }
    }

    fn draw_mode_section(&mut self, ui: &Ui) {
        ui.text(format!("Mode: {}", self.mode.label()));
        let avail = ui.content_region_avail()[0].max(120.0);
        let btn_w = ((avail - 4.0) * 0.5).floor().max(56.0);
        if toggle_button(
            ui,
            "Simple##ff-face-mode-simple",
            self.mode == GuiFreeformFaceMode::Simple,
            [btn_w, 22.0],
        ) {
            self.mode = GuiFreeformFaceMode::Simple;
        }
        ui.same_line_with_spacing(0.0, 4.0);
        if toggle_button(
            ui,
            "Edge##ff-face-mode-edge",
            self.mode == GuiFreeformFaceMode::Edge,
            [btn_w, 22.0],
        ) {
            self.mode = GuiFreeformFaceMode::Edge;
        }
    }

    fn draw_sides_section(&mut self, ui: &Ui) {
        ui.text(format!("Sides: {}", self.sides.label()));
        let avail = ui.content_region_avail()[0].max(120.0);
        let btn_w = ((avail - 4.0) * 0.5).floor().max(56.0);
        if toggle_button(
            ui,
            "Four##ff-face-sides-four",
            self.sides == GuiFreeformFaceSides::Four,
            [btn_w, 22.0],
        ) {
            self.sides = GuiFreeformFaceSides::Four;
        }
        ui.same_line_with_spacing(0.0, 4.0);
        if toggle_button(
            ui,
            "Multiple##ff-face-sides-multiple",
            self.sides == GuiFreeformFaceSides::Multiple,
            [btn_w, 22.0],
        ) {
            self.sides = GuiFreeformFaceSides::Multiple;
        }
    }

    fn draw_footer(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        ui.separator();
        let avail = ui.content_region_avail()[0].max(80.0);
        if widget_abi::button(ui, "Done", [avail, 24.0]) {
            self.close(actions);
        }
    }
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
