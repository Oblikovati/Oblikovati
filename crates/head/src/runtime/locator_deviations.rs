// SPDX-License-Identifier: GPL-2.0-only
//! Deviation Table shows the values of all deviation locators, and Deviation Panel tells what the
//! view shows of them (#4405).

use super::{LOCATOR, cleanup::TABLE};
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_workspace::DocumentFiles;

/// The name of the change in the list of the undo steps.
const DISPLAY_STEP: &str = "Deviation Display";

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn deviation_table(&mut self) -> Option<PropertyPanelSpec> {
        let document = self.workspace.active_document_id()?;
        let evaluated = self.workspace.evaluate_part(document).ok()?;
        let part = self.workspace.active_document()?.as_part()?.document();
        Some(evaluated.deviation_table(part, TABLE))
    }

    /// The open table gets the values of the changed model.
    pub(super) fn follow_deviation_table(&mut self) {
        let open = self.frame.locators.cleanup.as_ref();
        let is_open = open.is_some_and(|(command, _)| *command == TABLE);
        if !is_open || !self.cleanup_panel_is_open() {
            return;
        }
        if let Some(panel) = self.deviation_table() {
            self.shell.update_property_panel(panel);
        }
    }

    /// The identity of a row is the one of its locator.
    pub(super) fn select_table_row(&mut self, row: &str) {
        self.select_items(vec![format!("{LOCATOR}{row}")]);
        self.report_model_selection();
    }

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
mod tests;
