// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Freeform Align Form (#3918).
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiFreeformAction, GuiShellAction};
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

impl DockableWindow for FreeformAlignDialog {}

impl FreeformAlignDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(WINDOW_TITLE, &self.dock)
    }

    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        self.document?;
        Some(self.active_selector.status_prompt(self.mode))
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if state.document.is_none() || state.authoring != GuiAuthoringContext::Freeform {
            return;
        }
        self.document = state.document;
        self.mode = GuiFreeformAlignMode::Vertex;
        self.active_selector = GuiFreeformAlignSelector::Geometry;
        self.dock.set_open(true);
        actions.push(GuiShellAction::Freeform(GuiFreeformAction::AlignForm(
            GuiFreeformAlignAction::Begin,
        )));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::AlignForm(
                GuiFreeformAlignAction::Cancel,
            )));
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
        if self.document != state.document || state.authoring != GuiAuthoringContext::Freeform {
            self.close(actions);
            return;
        }
        let align = state
            .freeform_align
            .as_ref()
            .filter(|a| a.active)
            .cloned()
            .unwrap_or_default();
        self.mode = align.mode;
        self.active_selector = align.active_selector;

        let height = 248.0_f32.min((area.bottom - area.top) - 12.0).max(200.0);
        widget_abi::fit_viewport_properties(ui, WINDOW_TITLE, area, [292.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        let mut accepted = false;
        let mut cancelled = false;

        Self::dockable_window(ui, WINDOW_TITLE, &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                WINDOW_TITLE,
                "##freeform-align-adv",
                &mut self.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            self.draw_mode_controls(ui, &align, actions);
            ui.separator();
            self.draw_selectors(ui, &align, actions);
            ui.separator();
            draw_flip_row(ui, align.flip, actions);
            ui.separator();
            let (ok_clicked, cancel_clicked) = draw_footer(ui, align.preview_valid);
            accepted = ok_clicked;
            cancelled = cancel_clicked;
        });

        if accepted {
            self.document = None;
            self.dock.set_open(false);
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::AlignForm(
                GuiFreeformAlignAction::Commit,
            )));
        } else if cancelled || !open {
            self.close(actions);
        }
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

fn draw_footer(ui: &Ui, ok_enabled: bool) -> (bool, bool) {
    let avail = ui.content_region_avail()[0].max(120.0);
    let btn_w = ((avail - 6.0) * 0.5).floor().max(56.0);
    let ok = {
        let _disabled = ui.begin_disabled(!ok_enabled);
        widget_abi::button(ui, "OK", [btn_w, 24.0])
    };
    ui.same_line_with_spacing(0.0, 6.0);
    let cancel = widget_abi::button(ui, "Cancel", [btn_w, 24.0]);
    (ok && ok_enabled, cancel)
}

#[cfg(test)]
mod tests {
    use super::*;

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
