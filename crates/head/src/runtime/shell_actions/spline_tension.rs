// SPDX-License-Identifier: GPL-2.0-only
//! The Spline Tension window of the selected interpolation spline (#4430).

use crate::runtime::DesktopRuntime;
use oblikovati_command_core::{SketchOverlaySampler, SketchRenderPlane};
use oblikovati_gui::{GuiShellAction, GuiTensionChange};
use oblikovati_workspace::DocumentFiles;
use std::sync::Arc;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Use a control of the window; `None` for each other action.
    pub(in crate::runtime) fn spline_tension_action(
        &mut self,
        action: &GuiShellAction,
    ) -> Option<Result<(), String>> {
        let GuiShellAction::SplineTension(change) = action else {
            return None;
        };
        Some(self.change_spline_tension(*change))
    }

    pub(super) fn open_spline_tension(&mut self) -> Result<(), String> {
        let now = self.workspace.selected_spline_tension();
        let now = now.ok_or("Spline Tension: expected a selected interpolation spline")?;
        self.frame.spline_tension = Some(now);
        self.status_message = "Set the tension of the spline, and accept it".into();
        Ok(())
    }

    /// The accepted tension while the window is open. Without its spline, the window closes.
    pub(in crate::runtime) fn shown_spline_tension(&self) -> Option<u8> {
        self.frame.spline_tension?;
        self.workspace.selected_spline_tension()
    }

    /// Close the window with its spline. Otherwise the next selected spline opens it again behind
    /// a menu, and the user cannot use it.
    pub(in crate::runtime) fn end_tension_without_spline(&mut self) {
        if self.workspace.selected_spline_tension().is_none() {
            self.frame.spline_tension = None;
        }
    }

    /// The curve with the tension of the open window, beside the curve of the sketch.
    pub(in crate::runtime) fn tension_strokes(
        &self,
        plane: SketchRenderPlane,
    ) -> Option<Arc<dyn SketchOverlaySampler>> {
        let tension = self.frame.spline_tension?;
        self.workspace.preview_spline_tension(tension, plane)
    }

    fn change_spline_tension(&mut self, change: GuiTensionChange) -> Result<(), String> {
        self.frame.spline_tension = match change {
            GuiTensionChange::Preview(tension) => Some(tension),
            GuiTensionChange::Accept(_) | GuiTensionChange::Cancel => None,
        };
        if let GuiTensionChange::Accept(tension) = change {
            let changed = self.workspace.set_selected_spline_tension(tension);
            changed.map_err(|cause| cause.to_string())?;
            self.sync_display_from_workspace()?;
        }
        if self.frame.spline_tension.is_none() {
            self.status_message = self.resting_status();
        }
        Ok(())
    }
}
