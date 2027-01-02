// SPDX-License-Identifier: GPL-2.0-only
//! The panels that work on the locators of the document: Delete Locators, Pick Locator, Deviation
//! Table, and Deviation Panel (#4405).

use super::DesktopRuntime;
use oblikovati_command_core::{PanelValue, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;

const DELETE: &str = "Inspect.DeleteLocators";
const PICK: &str = "Select.PickLocator";
pub(super) const TABLE: &str = "Inspect.DeviationTable";
const DISPLAY: &str = "Inspect.DeviationPanel";

/// The fields of the open panel that the user changed.
pub(super) type ChangedFields = Vec<(String, PanelValue)>;

/// The command of the open panel, and its fields.
pub(super) type TypesPanel = (&'static str, ChangedFields);

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_locator_types_command(&mut self, command: &str) -> Result<bool, String> {
        let Some(command) = [DELETE, PICK, TABLE, DISPLAY]
            .into_iter()
            .find(|it| *it == command)
        else {
            return Ok(false);
        };
        let fields = self.first_fields(command);
        let panel = self.cleanup_panel(command, &fields);
        let panel = panel.ok_or_else(|| format!("{command}: expected an open part"))?;
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.locators.cleanup = Some((command, fields));
        self.shell.open_property_panel(panel);
        self.status_message = prompt_of(command).into();
        Ok(true)
    }

    /// The table starts with the name of a file.
    fn first_fields(&self, command: &str) -> ChangedFields {
        match command {
            TABLE => self.first_table_fields(),
            _ => Vec::new(),
        }
    }

    fn cleanup_panel(
        &mut self,
        command: &str,
        fields: &[(String, PanelValue)],
    ) -> Option<PropertyPanelSpec> {
        if command == TABLE {
            return self.deviation_table_panel(fields);
        }
        let part = self.workspace.active_document()?.as_part()?.document();
        Some(match command {
            DISPLAY => part.deviation_panel(command, fields),
            PICK => part.pick_locator_panel(command, fields),
            _ => part.delete_locators_panel(command, fields),
        })
    }

    pub(in crate::runtime) fn cleanup_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        let open = self.frame.locators.cleanup.as_ref().zip(spec);
        open.is_some_and(|((command, _), spec)| spec.command_id == *command)
            || self.model_check_is_open()
    }

    pub(super) fn edit_cleanup_panel(&mut self, field: &str, value: &PanelValue) -> bool {
        if !self.cleanup_panel_is_open() {
            return false;
        }
        let Some((command, mut fields)) = self.frame.locators.cleanup.take() else {
            return false;
        };
        if command == TABLE {
            self.edit_deviation_table(&mut fields, (field, value));
        } else {
            fields.push((field.to_owned(), value.clone()));
        }
        if let Some(panel) = self.cleanup_panel(command, &fields) {
            self.shell.update_property_panel(panel);
        }
        self.frame.locators.cleanup = Some((command, fields));
        true
    }

    /// Start the picks, or delete the locators. The panel stays open when nothing is there to
    /// delete.
    pub(in crate::runtime) fn commit_cleanup_panel(&mut self, keep_open: bool) -> bool {
        self.close_model_check() || self.accept_cleanup_panel(keep_open)
    }

    fn accept_cleanup_panel(&mut self, keep_open: bool) -> bool {
        if !self.cleanup_panel_is_open() {
            return false;
        }
        if let Some((_, fields)) = self.frame.locators.cleanup.take_if(|it| it.0 == PICK) {
            self.pick_chosen_locators(fields);
            return true;
        }
        match self.run_cleanup_panel() {
            Ok(()) if !keep_open => {
                self.frame.locators.cleanup = None;
                self.shell.close_property_panel();
            }
            Ok(()) => {}
            Err(reason) => self.status_message = reason,
        }
        true
    }

    /// The panel covers the view, thus Apply also closes it before the first click.
    fn pick_chosen_locators(&mut self, types: ChangedFields) {
        self.shell.close_property_panel();
        self.start_locator_picks();
        self.frame.locators.pickable = types;
    }

    fn run_cleanup_panel(&mut self) -> Result<(), String> {
        match self.frame.locators.cleanup {
            Some((TABLE, _)) => Ok(()),
            Some((DISPLAY, _)) => self.set_deviation_display(),
            _ => self.delete_chosen_locators(),
        }
    }

    fn delete_chosen_locators(&mut self) -> Result<(), String> {
        let open = self.frame.locators.cleanup.clone();
        let fields = open.map(|(_, fields)| fields).unwrap_or_default();
        let picked = self.picked_locators();
        let document = self.workspace.active_document_id();
        let document = document.ok_or("Delete Locators: expected an open part")?;
        let deleted = self
            .workspace
            .edit_part(document, "Delete Locators", |part| {
                part.delete_locators(&fields, &picked).map(|_| ())
            });
        deleted.map_err(|cause| cause.to_string())?;
        self.forget_deleted_locators();
        self.status_message = "Locators deleted".into();
        self.refresh_locators();
        Ok(())
    }
}

fn prompt_of(command: &str) -> &'static str {
    match command {
        PICK => "Select the types of the locators to pick",
        TABLE => "The table follows the model",
        DISPLAY => "Set what the view shows of the deviation locators",
        _ => "Select the types of the locators to delete",
    }
}
