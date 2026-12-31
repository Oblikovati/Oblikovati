// SPDX-License-Identifier: GPL-2.0-only
//! The panel `Project to 3D Sketch` of an open 2D sketch: its start and its OK (#4430).

use super::{DesktopRuntime, sketch3d_panels_helpers::Sketch3DPicks};
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_gui::Sketch3DPanelKind;
use oblikovati_viewport::ViewportEvent;
use oblikovati_workspace::DocumentFiles;

pub(super) const PROJECT_TO_3D_SKETCH: &str = "Sketch.ProjectTo3DSketch";

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn open_planar_projection(&mut self) -> Result<(), String> {
        if self.active_sketch().is_none() {
            return Err("Project to 3D Sketch: expected an open 2D sketch, found none".into());
        }
        self.open_sketch3d_panel(Sketch3DPanelKind::ProjectTo3DSketch, ToolLaunchMode::Create);
        Ok(())
    }

    /// The 2D sketch is open below the panel, and it would take a click on a face as its own.
    pub(super) fn try_route_projection_target(&mut self, event: &ViewportEvent) -> bool {
        self.active_sketch3d_panel() == Some(Sketch3DPanelKind::ProjectTo3DSketch)
            && self.try_route_sketch3d_pointer_event(event)
    }

    /// The 2D sketch stays open, thus the user can continue in it.
    pub(super) fn commit_planar_projection(
        &mut self,
        picks: &Sketch3DPicks<'_>,
    ) -> Result<String, String> {
        let targets = picks.non_empty_refs("faces");
        let projected = self.workspace.project_open_sketch_to_spatial(&targets);
        projected.map_err(|cause| cause.to_string())?;
        self.shell.forget_origin_row();
        Ok("Ready".into())
    }
}
