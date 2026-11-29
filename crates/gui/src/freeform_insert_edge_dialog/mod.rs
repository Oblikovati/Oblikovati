// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Freeform Insert Edge (#3918).
mod controls;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiFreeformAction, GuiShellAction};
use imgui::Ui;
pub use types::{
    GuiFreeformInsertEdgeAction, GuiFreeformInsertEdgeMode, GuiFreeformInsertEdgePick,
    GuiFreeformInsertEdgePreview, GuiFreeformInsertEdgePreviewState, GuiFreeformInsertEdgeRequest,
    GuiFreeformInsertEdgeSelection, GuiFreeformInsertEdgeSide,
};

pub(crate) struct FreeformInsertEdgeDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) selected_edge: Option<GuiFreeformInsertEdgeSelection>,
    pub(super) location_text: String,
    pub(super) side: GuiFreeformInsertEdgeSide,
    pub(super) mode: GuiFreeformInsertEdgeMode,
    presets_shown: bool,
    attempted: Option<GuiFreeformInsertEdgeRequest>,
    consumed_pick_seq: u64,
}

impl Default for FreeformInsertEdgeDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            selected_edge: None,
            location_text: "0.5".to_string(),
            side: GuiFreeformInsertEdgeSide::Single,
            mode: GuiFreeformInsertEdgeMode::Simple,
            presets_shown: false,
            attempted: None,
            consumed_pick_seq: 0,
        }
    }
}

impl DockableWindow for FreeformInsertEdgeDialog {}

impl FreeformInsertEdgeDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Insert Edge", &self.dock)
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if state.document.is_none() || state.authoring != GuiAuthoringContext::Freeform {
            return;
        }
        self.document = state.document;
        self.selected_edge = None;
        self.location_text = "0.5".to_string();
        self.side = GuiFreeformInsertEdgeSide::Single;
        self.mode = GuiFreeformInsertEdgeMode::Simple;
        self.attempted = None;
        self.consumed_pick_seq = state
            .freeform_insert_edge_pick
            .as_ref()
            .map_or(0, |pick| pick.sequence);
        self.dock.set_open(true);
        actions.push(GuiShellAction::Freeform(GuiFreeformAction::InsertEdge(
            GuiFreeformInsertEdgeAction::Open,
        )));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            self.selected_edge = None;
            self.attempted = None;
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::InsertEdge(
                GuiFreeformInsertEdgeAction::Clear,
            )));
        }
    }

    pub(super) fn close_after_commit(&mut self) {
        self.document = None;
        self.dock.set_open(false);
        self.selected_edge = None;
        self.attempted = None;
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
        self.consume_pick(state);
        let height = 336.0_f32.min((area.bottom - area.top) - 12.0).max(240.0);
        widget_abi::fit_viewport_properties(ui, "Insert Edge", area, [312.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, "Insert Edge", &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                "Insert Edge",
                "##freeform-insert-edge-adv",
                &mut self.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            self.draw_body(ui, state);
            let footer_request = self.current_request(state);
            self.draw_footer(ui, state, footer_request.as_ref(), actions);
        });
        if !open {
            self.close(actions);
            return;
        }
        if self.document.is_some() {
            let next_request = self.current_request(state);
            self.sync_preview(next_request, actions);
        }
    }

    fn consume_pick(&mut self, state: &GuiCommandState) {
        let Some(pick) = state.freeform_insert_edge_pick.as_ref() else {
            return;
        };
        if pick.document != self.document.unwrap_or(0) || pick.sequence <= self.consumed_pick_seq {
            return;
        }
        self.consumed_pick_seq = pick.sequence;
        self.selected_edge = Some(pick.edge.clone());
    }

    pub(super) fn parsed_location(&self) -> Option<f64> {
        let v = self.location_text.trim().parse::<f64>().ok()?;
        (v.is_finite() && v > 0.0 && v < 1.0).then_some(v)
    }

    fn current_request(&self, state: &GuiCommandState) -> Option<GuiFreeformInsertEdgeRequest> {
        let document = state.document?;
        let generation = state.document_generation?;
        let edge = self.selected_edge.clone()?;
        let location = self.parsed_location()?;
        Some(GuiFreeformInsertEdgeRequest {
            document,
            generation,
            edge,
            location,
            side: self.side,
            mode: self.mode,
        })
    }

    fn sync_preview(
        &mut self,
        request: Option<GuiFreeformInsertEdgeRequest>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if request == self.attempted {
            return;
        }
        self.attempted = request.clone();
        if let Some(req) = request {
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::InsertEdge(
                GuiFreeformInsertEdgeAction::Preview(Box::new(req)),
            )));
        }
    }
}
