// SPDX-License-Identifier: GPL-2.0-only
//! Dockable dialog for 3D Model > Surface > Trim (Trim Surface, #3918).
mod controls;
pub mod types;

use crate::declarative::view_models::feature::{SurfaceTrimSide, SurfaceTrimTool};
use crate::dockable_window::DockableWindow;
use crate::widget_abi;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_foundation::DatumFeatureId as FeatureId;
pub use types::{
    GuiSurfaceTrimAction, GuiSurfaceTrimEditSeed, GuiSurfaceTrimPick, GuiSurfaceTrimPickKind,
    GuiSurfaceTrimPickMode, GuiSurfaceTrimPreview, GuiSurfaceTrimPreviewState,
    GuiSurfaceTrimRequest,
};

pub(crate) struct SurfaceTrimDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) editing: Option<FeatureId>,
    pub(super) tool: Option<SurfaceTrimTool>,
    pub(super) target_body: Option<Vec<u8>>,
    pub(super) remove_side: Option<SurfaceTrimSide>,
    pub(super) pick_mode: GuiSurfaceTrimPickMode,
    attempted: Option<GuiSurfaceTrimRequest>,
    pub(super) submitted: Option<GuiSurfaceTrimRequest>,
    pub(super) reopen_after_commit: bool,
    consumed_pick_seq: u64,
    last_browser_feature: Option<FeatureId>,
}

impl Default for SurfaceTrimDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            editing: None,
            tool: None,
            target_body: None,
            remove_side: None,
            pick_mode: GuiSurfaceTrimPickMode::CuttingTool,
            attempted: None,
            submitted: None,
            reopen_after_commit: false,
            consumed_pick_seq: 0,
            last_browser_feature: None,
        }
    }
}

impl crate::dockable_window::DockableWindow for SurfaceTrimDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(
    SurfaceTrimDialog,
    "Trim Surface"
);

impl SurfaceTrimDialog {
    pub(super) fn set_pick_mode(
        &mut self,
        mode: GuiSurfaceTrimPickMode,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.pick_mode = mode;
        actions.push(GuiShellAction::SurfaceTrim(
            GuiSurfaceTrimAction::SetPickMode(mode),
        ));
    }

    pub(super) fn is_complete(&self) -> bool {
        self.tool.is_some() && self.target_body.is_some() && self.remove_side.is_some()
    }

    pub(super) fn request(&self, state: &GuiCommandState) -> Option<GuiSurfaceTrimRequest> {
        let document = self.document?;
        let generation = state.document_generation?;
        Some(GuiSurfaceTrimRequest {
            document,
            generation,
            feature: self.editing,
            tool: self.tool.clone(),
            target_body: self.target_body.clone(),
            remove_side: self.remove_side,
        })
    }

    fn consume_picks(
        &mut self,
        state: &GuiCommandState,
        browser_plane: Option<&str>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if let Some(plane_ref) = browser_plane
            && let Some(tool) = controls::parse_browser_plane_tool(plane_ref)
        {
            self.accept_tool(tool, actions);
        }
        if let Some(id) = crate::feature_properties::poll_selected_work_plane(
            state,
            &mut self.last_browser_feature,
        ) {
            self.accept_tool(SurfaceTrimTool::WorkPlane(id), actions);
        }
        let Some(pick) = &state.surface_trim_pick else {
            return;
        };
        if pick.sequence <= self.consumed_pick_seq {
            return;
        }
        self.consumed_pick_seq = pick.sequence;
        match &pick.kind {
            GuiSurfaceTrimPickKind::CuttingTool(tool) => {
                self.accept_tool(tool.clone(), actions);
            }
            GuiSurfaceTrimPickKind::RemoveRegion {
                target_body,
                remove_side,
            } => {
                self.target_body = Some(target_body.clone());
                self.remove_side = Some(*remove_side);
            }
        }
    }

    fn accept_tool(&mut self, tool: SurfaceTrimTool, actions: &mut Vec<GuiShellAction>) {
        self.tool = Some(tool);
        self.set_pick_mode(GuiSurfaceTrimPickMode::Remove, actions);
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: crate::application::document_creation::workspaces::WorkspaceArea,
        browser_plane: Option<&str>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.synchronize(state, actions);
        if self.document.is_none() {
            return;
        }
        self.consume_picks(state, browser_plane, actions);
        let height = ((area.bottom - area.top) - 24.0).clamp(180.0, 240.0);
        widget_abi::fit_viewport_properties(ui, "Trim Surface", area, [280.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, "Trim Surface", &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            ui.text("Trim Surface");
            ui.separator();
            let footer_h = 38.0;
            let body_h = (ui.content_region_avail()[1] - footer_h).max(76.0);
            ui.child_window("##surface-trim-body")
                .size([0.0, body_h])
                .build(|| {
                    self.draw_cutting_tool_row(ui, actions);
                    ui.spacing();
                    self.draw_remove_row(ui, actions);
                    if let Some(preview) = &state.surface_trim_preview
                        && let GuiSurfaceTrimPreview::Failed(msg) = &preview.result
                    {
                        ui.spacing();
                        ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {msg}"));
                    }
                });
            self.refresh_preview(state, actions);
            ui.separator();
            self.draw_footer_controls(ui, state, actions);
        });
        if !open {
            self.close(actions);
        }
    }
}

crate::feature_properties::part_dialog_macros::impl_part_simple_sync_and_preview! {
    SurfaceTrimDialog,
    sync_fn: synchronize,
    shell_variant: SurfaceTrim,
    action: GuiSurfaceTrimAction,
    reopen_with_actions: |this: &mut SurfaceTrimDialog, state, actions| {
        this.open(state, None, actions);
    }
}

crate::feature_properties::part_dialog_macros::impl_part_close!(
    SurfaceTrimDialog,
    GuiShellAction::SurfaceTrim(GuiSurfaceTrimAction::Clear),
    |this| {
        this.editing = None;
        this.tool = None;
        this.target_body = None;
        this.remove_side = None;
        this.pick_mode = GuiSurfaceTrimPickMode::CuttingTool;
        this.attempted = None;
        this.submitted = None;
        this.reopen_after_commit = false;
    }
);

crate::feature_properties::part_dialog_macros::impl_part_open!(
    SurfaceTrimDialog,
    with_actions,
    |this, state, edit, actions| {
        this.reopen_after_commit = false;
        this.consumed_pick_seq = state
            .surface_trim_pick
            .as_ref()
            .map_or(0, |pick| pick.sequence);
        this.last_browser_feature = state.browser.as_ref().and_then(|b| b.selected_feature);
        if let Some(id) = edit
            && let Some(seed) = state
                .browser
                .as_ref()
                .and_then(|browser| browser.surface_trim_edits.get(&id))
        {
            this.tool = Some(seed.tool.clone());
            this.target_body = Some(seed.target_body.clone());
            this.remove_side = Some(seed.remove_side);
            this.pick_mode = GuiSurfaceTrimPickMode::Remove;
            actions.push(GuiShellAction::SurfaceTrim(GuiSurfaceTrimAction::OpenEdit(
                id,
            )));
            actions.push(GuiShellAction::SurfaceTrim(
                GuiSurfaceTrimAction::SetPickMode(this.pick_mode),
            ));
            return;
        }
        this.tool = None;
        this.target_body = None;
        this.remove_side = None;
        this.pick_mode = GuiSurfaceTrimPickMode::CuttingTool;
        actions.push(GuiShellAction::SurfaceTrim(GuiSurfaceTrimAction::Open));
        actions.push(GuiShellAction::SurfaceTrim(
            GuiSurfaceTrimAction::SetPickMode(this.pick_mode),
        ));
    }
);
