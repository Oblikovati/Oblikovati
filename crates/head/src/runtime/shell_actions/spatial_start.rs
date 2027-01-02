// SPDX-License-Identifier: GPL-2.0-only
//! What Start 3D Sketch does: it finishes, opens, or creates a 3D sketch (#4430).

use super::{WireRequest, open_request, wire_count};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{CreateSketch3DArgs, METHOD_SKETCH3_D_CREATE};
use oblikovati_foundation::DocumentSketchId;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The button is a switch: it finishes the open 3D sketch. Else it opens the 3D sketch that is
    /// selected in the browser, and without one it creates a sketch.
    pub(super) fn start_spatial_sketch(&mut self) -> Result<(), String> {
        if self.edited_spatial_sketch().is_some() {
            return self.finish_spatial_sketch();
        }
        let chosen = self.selected_browser_sketch().map(DocumentSketchId);
        if chosen.and_then(|id| self.spatial_index(id)).is_some() {
            return self.edit_chosen_spatial_sketch();
        }
        self.create_spatial_sketch()
    }

    /// The new sketch is open at once. This is one undo step.
    fn create_spatial_sketch(&mut self) -> Result<(), String> {
        if !self.is_active_part() {
            return Err("3D sketch: expected an open part document".into());
        }
        self.leave_edited_sketch()?;
        let sketch_index = wire_count(self.spatial_sketches().len())?;
        let requests = [
            WireRequest::new(METHOD_SKETCH3_D_CREATE, &CreateSketch3DArgs::default())?,
            open_request(sketch_index)?,
        ];
        self.run_as_one_step("Create 3D Sketch", &requests)?;
        self.status_message = "Ready".into();
        Ok(())
    }
}
