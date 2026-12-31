// SPDX-License-Identifier: GPL-2.0-only
//! Delete Locators: the panel with the types, and one step for all of them (#4405).

use super::DesktopRuntime;
use oblikovati_command_core::{PanelValue, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;

const COMMAND: &str = "Inspect.DeleteLocators";

/// The fields of the open panel that the user changed.
pub(super) type ChangedFields = Vec<(String, PanelValue)>;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_delete_locators_command(&mut self, command: &str) -> Result<bool, String> {
        if command != COMMAND {
            return Ok(false);
        }
        let panel = self.cleanup_panel(&[]);
        let panel = panel.ok_or("Delete Locators: expected an open part")?;
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.locators.cleanup = Some(Vec::new());
        self.shell.open_property_panel(panel);
        self.status_message = "Select the types of the locators to delete".into();
        Ok(true)
    }

    fn cleanup_panel(&self, fields: &[(String, PanelValue)]) -> Option<PropertyPanelSpec> {
        let part = self.workspace.active_document()?.as_part()?.document();
        Some(part.delete_locators_panel(COMMAND, fields))
    }

    pub(in crate::runtime) fn cleanup_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        self.frame.locators.cleanup.is_some() && spec.is_some_and(|it| it.command_id == COMMAND)
    }

    pub(super) fn edit_cleanup_panel(&mut self, field: &str, value: &PanelValue) -> bool {
        if !self.cleanup_panel_is_open() {
            return false;
        }
        let mut fields = self.frame.locators.cleanup.take().unwrap_or_default();
        fields.push((field.to_owned(), value.clone()));
        if let Some(panel) = self.cleanup_panel(&fields) {
            self.shell.update_property_panel(panel);
        }
        self.frame.locators.cleanup = Some(fields);
        true
    }

    /// Delete the locators. The panel stays open when nothing is there to delete.
    pub(in crate::runtime) fn commit_cleanup_panel(&mut self, keep_open: bool) -> bool {
        if !self.cleanup_panel_is_open() {
            return false;
        }
        match self.delete_chosen_locators() {
            Ok(()) if !keep_open => {
                self.frame.locators.cleanup = None;
                self.shell.close_property_panel();
            }
            Ok(()) => {}
            Err(reason) => self.status_message = reason,
        }
        true
    }

    fn delete_chosen_locators(&mut self) -> Result<(), String> {
        let fields = self.frame.locators.cleanup.clone().unwrap_or_default();
        let document = self.workspace.active_document_id();
        let document = document.ok_or("Delete Locators: expected an open part")?;
        let deleted = self
            .workspace
            .edit_part(document, "Delete Locators", |part| {
                part.delete_locators(&fields).map(|_| ())
            });
        deleted.map_err(|cause| cause.to_string())?;
        self.status_message = "Locators deleted".into();
        self.refresh_locators();
        Ok(())
    }
}
