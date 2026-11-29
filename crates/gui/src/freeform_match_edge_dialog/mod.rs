// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Freeform Match Edge (#3918).
mod controls;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{
    GuiAuthoringContext, GuiCommandState, GuiFreeformAction, GuiFreeformMatchEdgeAction,
    GuiFreeformMatchEdgePickTarget, GuiFreeformMatchEdgeState, GuiShellAction,
};
use imgui::Ui;

const WINDOW_TITLE: &str = "Match Edge";

pub(crate) struct FreeformMatchEdgeDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    presets_shown: bool,
    pub(super) requested_tol_text: String,
    pub(super) failure_modal_open: bool,
}

impl Default for FreeformMatchEdgeDialog {
    fn default() -> Self {
        Self {
            dock: crate::dockable_lifecycle::DockableState::default(),
            document: None,
            presets_shown: false,
            requested_tol_text: "0.001 mm".to_owned(),
            failure_modal_open: false,
        }
    }
}

impl DockableWindow for FreeformMatchEdgeDialog {}

impl FreeformMatchEdgeDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(WINDOW_TITLE, &self.dock)
    }

    pub(crate) fn status_prompt(&self, state: &GuiCommandState) -> Option<&'static str> {
        self.document?;
        let target = state
            .freeform_match_edge
            .as_ref()
            .map(|m| m.pick_target)
            .unwrap_or_default();
        Some(match target {
            GuiFreeformMatchEdgePickTarget::FreeformEdge => "Select freeform edges to match",
            GuiFreeformMatchEdgePickTarget::TargetEdge => "Select target model edges",
        })
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if state.document.is_none() || state.authoring != GuiAuthoringContext::Freeform {
            return;
        }
        self.document = state.document;
        self.requested_tol_text = "0.001 mm".to_owned();
        self.failure_modal_open = false;
        self.dock.set_open(true);
        actions.push(GuiShellAction::Freeform(GuiFreeformAction::MatchEdge(
            GuiFreeformMatchEdgeAction::Begin,
        )));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            self.failure_modal_open = false;
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::MatchEdge(
                GuiFreeformMatchEdgeAction::Cancel,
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
        let live = state
            .freeform_match_edge
            .clone()
            .unwrap_or_else(|| GuiFreeformMatchEdgeState {
                active: true,
                ..Default::default()
            });
        let height = 310.0_f32.min((area.bottom - area.top) - 12.0).max(260.0);
        widget_abi::fit_viewport_properties(ui, WINDOW_TITLE, area, [320.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, WINDOW_TITLE, &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                WINDOW_TITLE,
                "##freeform-match-edge-adv",
                &mut self.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            self.draw_selectors(ui, &live, actions);
            ui.separator();
            self.draw_tolerance(ui, &live, actions);
            ui.separator();
            self.draw_continuity(ui, &live, actions);
            ui.separator();
            self.draw_footer(ui, &live, actions);
            self.draw_failure_modal(ui, &live, actions);
        });
        if !open {
            self.close(actions);
        }
    }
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
    fn match_edge_dialog_open_close_and_enablement() {
        let mut dialog = FreeformMatchEdgeDialog::default();
        let mut state = freeform_state();
        let mut actions = Vec::new();

        dialog.open(&state, &mut actions);
        assert_eq!(dialog.document, Some(1));
        assert_eq!(
            actions,
            vec![GuiShellAction::Freeform(GuiFreeformAction::MatchEdge(
                GuiFreeformMatchEdgeAction::Begin
            ))]
        );
        assert!(!GuiFreeformMatchEdgeAction::Commit.enabled(&state));

        state.freeform_match_edge = Some(GuiFreeformMatchEdgeState {
            active: true,
            freeform_edge_count: 1,
            target_edge_count: 1,
            ..Default::default()
        });
        assert!(GuiFreeformMatchEdgeAction::Commit.enabled(&state));

        actions.clear();
        dialog.close(&mut actions);
        assert_eq!(dialog.document, None);
        assert_eq!(
            actions,
            vec![GuiShellAction::Freeform(GuiFreeformAction::MatchEdge(
                GuiFreeformMatchEdgeAction::Cancel
            ))]
        );
    }
}
