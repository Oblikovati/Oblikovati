// SPDX-License-Identifier: GPL-2.0-only
//! Deviation Table while its window is open: the clicks and the file (#4405).

use super::{LOCATOR, cleanup::ChangedFields, cleanup::TABLE};
use crate::runtime::{
    DesktopRuntime,
    bill_window::{export::separated, write_file},
};
use oblikovati_command_core::{PanelValue, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;
use std::path::Path;

/// The fields of the window.
const FILE: &str = "file";
const REPLACE: &str = "replace";
pub(super) const SAVE: &str = "save";
const NEW_FILE: &str = "Deviations.csv";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The part measures only the deviations whose geometry changed.
    pub(super) fn deviation_table_panel(
        &mut self,
        fields: &[(String, PanelValue)],
    ) -> Option<PropertyPanelSpec> {
        let document = self.workspace.active_document_id()?;
        let evaluated = self.workspace.evaluate_part(document).ok()?;
        let part = self.workspace.active_document()?.as_part()?.document();
        Some(evaluated.deviation_table(part).panel(TABLE, fields))
    }

    /// The titles and the rows that the window shows.
    fn deviation_table_lines(&mut self, fields: &ChangedFields) -> Option<Vec<Vec<String>>> {
        let document = self.workspace.active_document_id()?;
        let evaluated = self.workspace.evaluate_part(document).ok()?;
        let part = self.workspace.active_document()?.as_part()?.document();
        Some(evaluated.deviation_table(part).lines(fields))
    }

    pub(super) fn first_table_fields(&self) -> ChangedFields {
        self.file_beside_front(NEW_FILE)
    }

    /// The field of a table with the `name` of a new file beside the document.
    pub(super) fn file_beside_front(&self, name: &str) -> ChangedFields {
        let path = Path::new(&self.folder_beside_front()).join(name);
        let path = PanelValue::Text(path.to_string_lossy().into_owned());
        vec![(FILE.to_owned(), path)]
    }

    /// The open table gets the values of the changed model.
    pub(super) fn follow_deviation_table(&mut self) {
        let open = self.frame.locators.cleanup.as_ref();
        let fields = open.filter(|(command, _)| *command == TABLE);
        let fields = fields.map(|(_, fields)| fields.clone());
        let Some(fields) = fields.filter(|_| self.cleanup_panel_is_open()) else {
            return;
        };
        if let Some(panel) = self.deviation_table_panel(&fields) {
            self.shell.update_property_panel(panel);
        }
    }

    /// A click on a row selects its locator. Save writes the file. Each other field changes what the
    /// table shows.
    pub(super) fn edit_deviation_table(
        &mut self,
        fields: &mut ChangedFields,
        (field, value): (&str, &PanelValue),
    ) {
        let locator = field.split('/').next().unwrap_or_default();
        if locator.parse::<u64>().is_ok() {
            self.select_items(vec![format!("{LOCATOR}{locator}")]);
            self.report_model_selection();
        } else if field == SAVE {
            self.save_table(fields, Self::deviation_table_lines);
        } else {
            fields.push((field.to_owned(), value.clone()));
        }
    }

    /// Write the `lines` of a table to the file in its `fields`. An existing file needs a second
    /// click, and its button is then "Replace".
    pub(super) fn save_table(
        &mut self,
        fields: &mut ChangedFields,
        lines: impl FnOnce(&mut Self, &ChangedFields) -> Option<Vec<Vec<String>>>,
    ) {
        let path = text_in(fields, FILE);
        if Path::new(&path).exists() && text_in(fields, REPLACE) != path {
            self.status_message = format!("{path} already exists. Click Replace to replace it");
            fields.push((REPLACE.to_owned(), PanelValue::Text(path)));
            return;
        }
        let Some(lines) = lines(self, fields) else {
            return;
        };
        let written = write_file(&path, &file_text(&lines));
        self.status_message = written.unwrap_or_else(|cause| cause);
        // The next Save must ask again.
        fields.retain(|(field, _)| field != REPLACE);
    }
}

fn file_text(lines: &[Vec<String>]) -> Vec<u8> {
    let lines = lines.iter().map(|line| line.iter().map(String::as_str));
    let lines: Vec<Vec<&str>> = lines.map(Iterator::collect).collect();
    separated(&lines, ',')
}

/// The last text of a field.
fn text_in(fields: &ChangedFields, wanted: &str) -> String {
    let mut texts = fields.iter().rev().filter(|(field, _)| field == wanted);
    match texts.next() {
        Some((_, PanelValue::Text(text))) => text.trim().to_owned(),
        _ => String::new(),
    }
}

#[cfg(test)]
#[path = "locator_table_tests.rs"]
mod tests;
