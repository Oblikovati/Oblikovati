// SPDX-License-Identifier: GPL-2.0-only
//! Deviation Panel tells what the view shows of the deviation locators (#4405).

use crate::runtime::DesktopRuntime;
use oblikovati_workspace::DocumentFiles;

/// The name of the change in the list of the undo steps.
const DISPLAY_STEP: &str = "Deviation Display";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Change the selected locators, or all of them, as one step. The open panel then starts with
    /// the kept values.
    pub(super) fn set_deviation_display(&mut self) -> Result<(), String> {
        let open = self.frame.locators.cleanup.as_ref();
        let fields = open.map_or_else(Vec::new, |(_, fields)| fields.clone());
        if fields.is_empty() {
            return Ok(());
        }
        let document = self.workspace.active_document_id();
        let document = document.ok_or("Deviation Panel: expected an open part")?;
        let picked = self.picked_locators();
        let set = self.workspace.edit_part(document, DISPLAY_STEP, |part| {
            part.set_deviation_display(&fields, &picked).map(|_| ())
        });
        set.map_err(|cause| cause.to_string())?;
        if let Some((_, fields)) = &mut self.frame.locators.cleanup {
            fields.clear();
        }
        self.refresh_locators();
        Ok(())
    }
}

#[cfg(test)]
#[path = "locator_deviations_tests.rs"]
pub(super) mod tests;
