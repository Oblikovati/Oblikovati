// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Freeform Align Form (#3918).
pub mod types;

use crate::widget_abi;
use crate::{GuiFreeformAction, GuiShellAction};
use imgui::{StyleColor, Ui};
pub use types::{
    GuiFreeformAlignAction, GuiFreeformAlignMode, GuiFreeformAlignSelector, GuiFreeformAlignState,
};

const WINDOW_TITLE: &str = "Align Form";

#[derive(Default)]
pub(crate) struct FreeformAlignDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    mode: GuiFreeformAlignMode,
    active_selector: GuiFreeformAlignSelector,
    presets_shown: bool,
}

impl crate::dockable_window::DockableWindow for FreeformAlignDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(
    FreeformAlignDialog,
    WINDOW_TITLE
);

crate::feature_properties::freeform_macros::impl_freeform_open!(
    FreeformAlignDialog,
    GuiShellAction::Freeform(GuiFreeformAction::AlignForm(GuiFreeformAlignAction::Begin)),
    |this, _state| {
        this.mode = GuiFreeformAlignMode::Vertex;
        this.active_selector = GuiFreeformAlignSelector::Geometry;
    }
);

crate::feature_properties::freeform_macros::impl_freeform_simple_panel! {
    dialog: FreeformAlignDialog,
    adv_id: "##freeform-align-adv",
    commit: GuiShellAction::Freeform(GuiFreeformAction::AlignForm(GuiFreeformAlignAction::Commit)),
    cancel: GuiShellAction::Freeform(GuiFreeformAction::AlignForm(GuiFreeformAlignAction::Cancel)),
    prepare: |this, state| {
        let align = state
            .freeform_align
            .as_ref()
            .filter(|a| a.active)
            .cloned()
            .unwrap_or_default();
        this.mode = align.mode;
        this.active_selector = align.active_selector;
        align
    },
    size: |_align| (292.0, 248.0, 200.0),
    body: |this, ui, align, actions| {
        this.draw_mode_controls(ui, align, actions);
        ui.separator();
        this.draw_selectors(ui, align, actions);
        ui.separator();
        draw_flip_row(ui, align.flip, actions);
        align.preview_valid
    }
}

impl FreeformAlignDialog {
    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        self.document?;
        Some(self.active_selector.status_prompt(self.mode))
    }

    fn draw_mode_controls(
        &mut self,
        ui: &Ui,
        align: &GuiFreeformAlignState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        ui.text("Mode");
        draw_mode_button(
            ui,
            GuiFreeformAlignMode::Vertex,
            align.mode == GuiFreeformAlignMode::Vertex,
            100.0,
            actions,
        );
        ui.same_line_with_spacing(0.0, 6.0);
        draw_mode_button(
            ui,
            GuiFreeformAlignMode::SymmetryPlane,
            align.mode == GuiFreeformAlignMode::SymmetryPlane,
            142.0,
            actions,
        );
    }

    fn draw_selectors(
        &mut self,
        ui: &Ui,
        align: &GuiFreeformAlignState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let geom_placeholder = match align.mode {
            GuiFreeformAlignMode::Vertex => "Select vertex",
            GuiFreeformAlignMode::SymmetryPlane => "Select symmetry plane",
        };
        let geom_summary = align.geometry_label.as_deref().unwrap_or(geom_placeholder);
        draw_selector_row(
            ui,
            "Geometry",
            geom_summary,
            self.active_selector == GuiFreeformAlignSelector::Geometry,
            GuiFreeformAlignSelector::Geometry,
            &mut self.active_selector,
            actions,
        );
        let plane_summary = align
            .target_plane_label
            .as_deref()
            .unwrap_or("Select plane");
        draw_selector_row(
            ui,
            "Target Plane",
            plane_summary,
            self.active_selector == GuiFreeformAlignSelector::TargetPlane,
            GuiFreeformAlignSelector::TargetPlane,
            &mut self.active_selector,
            actions,
        );
    }
}

fn draw_mode_button(
    ui: &Ui,
    mode: GuiFreeformAlignMode,
    active: bool,
    width: f32,
    actions: &mut Vec<GuiShellAction>,
) {
    let lit = ui.style_color(StyleColor::ButtonActive);
    let _highlight = active.then(|| ui.push_style_color(StyleColor::Button, lit));
    if widget_abi::button(ui, mode.label(), [width, 22.0]) {
        actions.push(GuiShellAction::Freeform(GuiFreeformAction::AlignForm(
            GuiFreeformAlignAction::SetMode(mode),
        )));
    }
}

fn draw_selector_row(
    ui: &Ui,
    label: &str,
    summary: &str,
    active: bool,
    selector: GuiFreeformAlignSelector,
    current: &mut GuiFreeformAlignSelector,
    actions: &mut Vec<GuiShellAction>,
) {
    let lit = ui.style_color(StyleColor::ButtonActive);
    let _highlight = active.then(|| ui.push_style_color(StyleColor::Button, lit));
    if widget_abi::button(ui, label, [104.0, 22.0]) {
        *current = selector;
        actions.push(GuiShellAction::Freeform(GuiFreeformAction::AlignForm(
            GuiFreeformAlignAction::SetActiveSelector(selector),
        )));
    }
    ui.same_line_with_spacing(0.0, 8.0);
    ui.text(summary);
}

fn draw_flip_row(ui: &Ui, flipped: bool, actions: &mut Vec<GuiShellAction>) {
    let lit = ui.style_color(StyleColor::ButtonActive);
    let _highlight = flipped.then(|| ui.push_style_color(StyleColor::Button, lit));
    if widget_abi::button(ui, "Flip", [72.0, 22.0]) {
        actions.push(GuiShellAction::Freeform(GuiFreeformAction::AlignForm(
            GuiFreeformAlignAction::ToggleFlip,
        )));
    }
    ui.same_line_with_spacing(0.0, 8.0);
    ui.text(if flipped { "Flipped" } else { "Normal" });
}

crate::feature_properties::part_dialog_macros::impl_part_close!(
    FreeformAlignDialog,
    GuiShellAction::Freeform(GuiFreeformAction::AlignForm(GuiFreeformAlignAction::Cancel,))
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GuiAuthoringContext, GuiCommandState};

    fn freeform_state() -> GuiCommandState {
        GuiCommandState {
            document: Some(1),
            authoring: GuiAuthoringContext::Freeform,
            certified_part_feature_available: true,
            ..Default::default()
        }
    }

    #[test]
    fn align_open_defaults_and_close_emit_actions() {
        let mut dialog = FreeformAlignDialog::default();
        let state = freeform_state();
        let mut actions = Vec::new();

        dialog.open(&state, &mut actions);
        assert_eq!(dialog.mode, GuiFreeformAlignMode::Vertex);
        assert_eq!(dialog.active_selector, GuiFreeformAlignSelector::Geometry);
        assert_eq!(
            dialog.status_prompt(),
            Some("Select a freeform vertex to align")
        );
        assert_eq!(
            actions,
            vec![GuiShellAction::Freeform(GuiFreeformAction::AlignForm(
                GuiFreeformAlignAction::Begin
            ))]
        );

        actions.clear();
        dialog.close(&mut actions);
        assert_eq!(dialog.status_prompt(), None);
        assert_eq!(
            actions,
            vec![GuiShellAction::Freeform(GuiFreeformAction::AlignForm(
                GuiFreeformAlignAction::Cancel
            ))]
        );
    }

    #[test]
    fn commit_action_requires_active_valid_preview() {
        let mut state = freeform_state();
        assert!(!GuiFreeformAlignAction::Commit.enabled(&state));

        state.freeform_align = Some(GuiFreeformAlignState {
            active: true,
            preview_valid: false,
            ..Default::default()
        });
        assert!(!GuiFreeformAlignAction::Commit.enabled(&state));

        state.freeform_align = Some(GuiFreeformAlignState {
            active: true,
            preview_valid: true,
            ..Default::default()
        });
        assert!(GuiFreeformAlignAction::Commit.enabled(&state));
    }
}
