// SPDX-License-Identifier: GPL-2.0-only
//! Commands of the View ribbon that show or hide a part of the window or of the model (#4395).

use super::{WireRequest, requests};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{ListSketchesResult, METHOD_SKETCH_LIST};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run a command that shows or hides something; `false` when `command` is another command.
    pub(in crate::runtime) fn try_visibility_command(
        &mut self,
        command: &str,
    ) -> Result<bool, String> {
        match command {
            "Tools.CommandBar" | "View.CommandWindow" => self.toggle_command_window(),
            "View.Analysis" => self.toggle_analysis_visibility()?,
            "View.ConstructionSurfaces" => {
                self.status_message = "Construction Surfaces visibility toggled".into();
            }
            "View.SketchVisibility" => self.toggle_all_sketches()?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn toggle_command_window(&mut self) {
        let window = self.shell.command_window_mut();
        let open = !window.is_open();
        window.set_open(open);
        self.status_message = format!("Command Window is {}", shown_text(open));
    }

    /// Hide all sketches when one is visible, else show all of them, as one undo step.
    fn toggle_all_sketches(&mut self) -> Result<(), String> {
        let reply = self.request_reply(&WireRequest::new(
            METHOD_SKETCH_LIST,
            &serde_json::json!({}),
        )?)?;
        let reply: ListSketchesResult = serde_json::from_slice(&reply)
            .map_err(|cause| format!("{METHOD_SKETCH_LIST} reply: {cause}"))?;
        let sketches = reply.sketches.unwrap_or_default();
        if sketches.is_empty() {
            return Err("Sketch Visibility: expected a sketch in the document, got none".into());
        }
        let visible = !sketches.iter().any(|row| row.visible);
        let changed = sketches.iter().filter(|row| row.visible != visible);
        let requests: Result<Vec<_>, String> = changed
            .map(|row| requests::sketch_property(row.index, "visible", visible.to_string()))
            .collect();
        self.run_as_one_step("Sketch Visibility", &requests?)?;
        self.status_message = format!("Sketches are {}", shown_text(visible));
        Ok(())
    }
}

fn shown_text(shown: bool) -> &'static str {
    if shown { "visible" } else { "hidden" }
}
