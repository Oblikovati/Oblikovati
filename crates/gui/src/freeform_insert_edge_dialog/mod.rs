// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Freeform Insert Edge (#3918).
mod controls;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::freeform::{FreeformDialogShell, FreeformPanelDialog};
use crate::feature_properties::freeform_macros::impl_freeform_shell_methods;
use crate::{GuiCommandState, GuiFreeformAction, GuiShellAction};
use imgui::Ui;
pub use types::{
    GuiFreeformInsertEdgeAction, GuiFreeformInsertEdgeMode, GuiFreeformInsertEdgePick,
    GuiFreeformInsertEdgePreview, GuiFreeformInsertEdgePreviewState, GuiFreeformInsertEdgeRequest,
    GuiFreeformInsertEdgeSelection, GuiFreeformInsertEdgeSide,
};

pub(crate) struct FreeformInsertEdgeDialog {
    shell: FreeformDialogShell<GuiFreeformInsertEdgeRequest>,
    pub(super) selected_edge: Option<GuiFreeformInsertEdgeSelection>,
    pub(super) location_text: String,
    pub(super) side: GuiFreeformInsertEdgeSide,
    pub(super) mode: GuiFreeformInsertEdgeMode,
}

impl Default for FreeformInsertEdgeDialog {
    fn default() -> Self {
        Self {
            shell: FreeformDialogShell::default(),
            selected_edge: None,
            location_text: "0.5".to_string(),
            side: GuiFreeformInsertEdgeSide::Single,
            mode: GuiFreeformInsertEdgeMode::Simple,
        }
    }
}

impl DockableWindow for FreeformInsertEdgeDialog {}

impl FreeformPanelDialog for FreeformInsertEdgeDialog {
    type Request = GuiFreeformInsertEdgeRequest;
    const TITLE: &'static str = "Insert Edge";
    const ADV_POPUP_ID: &'static str = "##freeform-insert-edge-adv";
    const SIZE: (f32, f32, f32) = (312.0, 336.0, 240.0);
    const ALLOW_PART: bool = false;

    fn shell(&self) -> &FreeformDialogShell<Self::Request> {
        &self.shell
    }

    fn shell_mut(&mut self) -> &mut FreeformDialogShell<Self::Request> {
        &mut self.shell
    }

    fn clear_action(&self) -> GuiShellAction {
        GuiShellAction::Freeform(GuiFreeformAction::InsertEdge(
            GuiFreeformInsertEdgeAction::Clear,
        ))
    }

    fn preview_action(&self, req: Self::Request) -> GuiShellAction {
        GuiShellAction::Freeform(GuiFreeformAction::InsertEdge(
            GuiFreeformInsertEdgeAction::Preview(Box::new(req)),
        ))
    }

    fn commit_action(&self, req: Self::Request) -> GuiShellAction {
        GuiShellAction::Freeform(GuiFreeformAction::InsertEdge(
            GuiFreeformInsertEdgeAction::Commit(Box::new(req)),
        ))
    }

    fn on_close(&mut self) {
        self.selected_edge = None;
    }

    fn consume_pick(&mut self, state: &GuiCommandState) {
        let Some(pick) = state.freeform_insert_edge_pick.as_ref() else {
            return;
        };
        if pick.document != self.shell.document.unwrap_or(0)
            || pick.sequence <= self.shell.consumed_pick_seq
        {
            return;
        }
        self.shell.consumed_pick_seq = pick.sequence;
        self.selected_edge = Some(pick.edge.clone());
    }

    fn current_request(&self, state: &GuiCommandState) -> Option<GuiFreeformInsertEdgeRequest> {
        Some(GuiFreeformInsertEdgeRequest {
            document: state.document?,
            generation: state.document_generation?,
            edge: self.selected_edge.clone()?,
            location: self.parsed_location()?,
            side: self.side,
            mode: self.mode,
        })
    }

    fn is_preview_ready(&self, state: &GuiCommandState, req: &Self::Request) -> bool {
        state
            .freeform_insert_edge_preview
            .as_ref()
            .is_some_and(|preview| {
                preview.request == *req
                    && matches!(preview.result, GuiFreeformInsertEdgePreview::Ready { .. })
            })
    }

    fn draw_body(&mut self, ui: &Ui, state: &GuiCommandState, _actions: &mut Vec<GuiShellAction>) {
        self.draw_controls(ui, state);
    }
}

impl_freeform_shell_methods!(
    FreeformInsertEdgeDialog,
    freeform_insert_edge_pick,
    GuiShellAction::Freeform(GuiFreeformAction::InsertEdge(
        GuiFreeformInsertEdgeAction::Open
    ))
);

impl FreeformInsertEdgeDialog {
    pub(super) fn parsed_location(&self) -> Option<f64> {
        let v = self.location_text.trim().parse::<f64>().ok()?;
        (v.is_finite() && v > 0.0 && v < 1.0).then_some(v)
    }
}
