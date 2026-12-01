// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 2D Sketch Project DWG Geometry (drawing-underlay projection) tool state and prompts.
use super::super::super::*;
use super::SketchProjectGeometryState;
use crate::sketch_tool::SketchToolState;
use oblikovati_gui::{
    GuiProjectDwgSelectionMode, GuiSketchProjectDwgStatus, GuiSketchProjectGeometryMode,
};

pub(in crate::owner) const PROJECT_DWG_SINGLE_PROMPT: &str =
    "Select drawing-underlay geometry to project (click or drag a window to select).";
pub(in crate::owner) const PROJECT_DWG_LOOPS_PROMPT: &str =
    "Select drawing closed or open loops to project.";
pub(in crate::owner) const PROJECT_DWG_BLOCKS_PROMPT: &str =
    "Select drawing blocks with click or window selection.";

pub(super) fn dwg_selection_prompt(mode: GuiProjectDwgSelectionMode) -> &'static str {
    match mode {
        GuiProjectDwgSelectionMode::SingleGeometry => PROJECT_DWG_SINGLE_PROMPT,
        GuiProjectDwgSelectionMode::Loops => PROJECT_DWG_LOOPS_PROMPT,
        GuiProjectDwgSelectionMode::Blocks => PROJECT_DWG_BLOCKS_PROMPT,
    }
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn start_sketch_project_dwg_geometry(&mut self) -> Result<bool, String> {
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.require_project_transaction_clear(edit.document)?;
        self.retire_sketch_tool()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_memory.projection_flyout_open = false;
        let initial = GuiSketchProjectDwgStatus {
            selection_mode: GuiProjectDwgSelectionMode::SingleGeometry,
            options_open: false,
            pinned: false,
            auto_fade: false,
            has_eligible_underlay: false,
        };
        self.sketch_tool = Some(SketchToolState::ProjectGeometry(Box::new(
            SketchProjectGeometryState {
                edit,
                generation,
                mode: GuiSketchProjectGeometryMode::ProjectDwg(initial),
                replace_target: None,
                project_to_3d: Default::default(),
            },
        )));
        self.placement_notice(dwg_selection_prompt(initial.selection_mode).into());
        Ok(true)
    }

    pub(super) fn set_sketch_project_dwg_mode(
        &mut self,
        selection_mode: GuiProjectDwgSelectionMode,
    ) -> Result<bool, String> {
        let Some(SketchToolState::ProjectGeometry(tool)) = self.sketch_tool.as_mut() else {
            return Ok(false);
        };
        let GuiSketchProjectGeometryMode::ProjectDwg(status) = &mut tool.mode else {
            return Ok(false);
        };
        status.selection_mode = selection_mode;
        self.placement_notice(dwg_selection_prompt(selection_mode).into());
        Ok(true)
    }

    pub(super) fn toggle_sketch_project_dwg_options(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::ProjectGeometry(tool)) = self.sketch_tool.as_mut() else {
            return Ok(false);
        };
        let GuiSketchProjectGeometryMode::ProjectDwg(status) = &mut tool.mode else {
            return Ok(false);
        };
        status.options_open = !status.options_open;
        Ok(true)
    }

    pub(super) fn toggle_sketch_project_dwg_pin(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::ProjectGeometry(tool)) = self.sketch_tool.as_mut() else {
            return Ok(false);
        };
        let GuiSketchProjectGeometryMode::ProjectDwg(status) = &mut tool.mode else {
            return Ok(false);
        };
        status.pinned = !status.pinned;
        Ok(true)
    }

    pub(super) fn toggle_sketch_project_dwg_auto_fade(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::ProjectGeometry(tool)) = self.sketch_tool.as_mut() else {
            return Ok(false);
        };
        let GuiSketchProjectGeometryMode::ProjectDwg(status) = &mut tool.mode else {
            return Ok(false);
        };
        status.auto_fade = !status.auto_fade;
        Ok(true)
    }

    pub(super) fn handle_sketch_project_dwg_click(
        &mut self,
        status: GuiSketchProjectDwgStatus,
    ) -> bool {
        if !status.has_eligible_underlay {
            // Converted sketch curves are not a retained drawing underlay: do not project
            // or create any selected-source preview.
            self.placement_notice(dwg_selection_prompt(status.selection_mode).into());
            return false;
        }
        false
    }
}
