// SPDX-License-Identifier: GPL-2.0-only
//! The Table Editor, the export of a table, and its commands in the browser (#4399).

use crate::runtime::{
    DesktopRuntime,
    bill_window::{export::separated, workbook, write_file},
    shell_actions::unavailable,
};
use oblikovati_gui::declarative::view_models::drawing::{
    GuiDrawingAnnotationDefinition as Annotation, GuiDrawingGeneralTableDefinition as Table,
};
use oblikovati_gui::{
    GuiDrawingSheetAction as Sheet, GuiTableAction, GuiTableEditor, GuiTableExport,
    GuiTableFormat as Format,
};
use oblikovati_workspace::DocumentFiles;
use std::sync::Arc;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The table with this name on the active sheet.
    fn sheet_table(&self, name: &str) -> Option<&Table> {
        let drawing = self.frame.projection.drawing()?;
        let sheet = drawing.sheets().get(drawing.active_sheet())?;
        sheet.annotations.iter().find_map(|item| match item {
            Annotation::GeneralTable(table) if table.name == name => Some(&**table),
            _ => None,
        })
    }

    /// A double-click on a table opens its editor; `false` where the sheet has no table.
    pub(super) fn edit_table_at(&mut self, at: [f64; 2]) -> bool {
        let Some(name) = self.workspace.sheet_table_at(at) else {
            return false;
        };
        self.open_table_editor(name);
        true
    }

    fn open_table_editor(&mut self, name: String) {
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.status_message = format!("Editing {name}");
        self.frame.sheet_tool.table.edited = Some(name);
    }

    /// Close the editor without its changes; `false` when it is not open.
    pub(in crate::runtime) fn close_table_editor(&mut self) -> bool {
        let was_open = self.frame.sheet_tool.table.edited.take().is_some();
        if was_open {
            self.status_message = "Ready".into();
        }
        was_open
    }

    /// The editor closes while an undo has removed its table from the sheet.
    pub(in crate::runtime) fn shown_table_editor(&self) -> Option<GuiTableEditor> {
        let tool = &self.frame.sheet_tool.table;
        let table = self.sheet_table(tool.edited.as_ref()?)?;
        let mut shown = tool.shown.borrow_mut();
        if shown.as_deref() != Some(table) {
            *shown = Some(Arc::new(table.clone()));
        }
        Some(GuiTableEditor {
            table: shown.clone()?,
            folder: self.folder_beside_front(),
        })
    }

    pub(in crate::runtime) fn table_action(&mut self, action: &GuiTableAction) {
        let done = match action {
            GuiTableAction::Apply(table) => self.change_table(table),
            GuiTableAction::Accept(table) => self.change_table(table).map(|()| {
                self.close_table_editor();
            }),
            GuiTableAction::Export(export) => return self.export_table(export),
            GuiTableAction::Source(file) => return self.take_table_source(file.as_deref()),
            GuiTableAction::Close => {
                self.close_table_editor();
                return;
            }
        };
        if let Err(cause) = done {
            self.tell_table_notice("Table Warning", cause);
        }
    }

    fn change_table(&mut self, table: &Table) -> Result<(), String> {
        let name = &table.name;
        let failed = |cause: &dyn std::fmt::Display| format!("Table {name:?}: {cause}");
        let value = serde_json::to_value(table).map_err(|cause| failed(&cause))?;
        let changed = self.workspace.change_sheet_table(value);
        changed.map_err(|cause| failed(&cause))?;
        self.status_message = format!("Changed {name}");
        self.sync_display_from_workspace().map(drop)
    }

    fn export_table(&mut self, export: &GuiTableExport) {
        let contents = export_contents(export);
        match contents.and_then(|contents| write_file(&export.path, &contents)) {
            Ok(message) => self.status_message = message,
            Err(cause) => self.tell_table_notice("Table Export Warning", cause),
        }
    }

    /// The commands of the menu of a table in the browser.
    pub(in crate::runtime::shell_actions) fn run_table_action(
        &mut self,
        action: &Sheet,
    ) -> Result<(), String> {
        match action {
            Sheet::SelectTable { table, .. } => {
                self.select_sheet_table(table);
                Ok(())
            }
            Sheet::EditTable { table, .. } => {
                self.open_table_editor(table.clone());
                Ok(())
            }
            Sheet::UpdateTable { table, .. } => self.update_table(table),
            Sheet::TurnTable {
                table, clockwise, ..
            } => self.turn_table(table, *clockwise),
            other => Err(unavailable(other)),
        }
    }

    fn select_sheet_table(&mut self, table: &str) {
        // The menu needs the state of the file at the time of the click.
        let is_outdated = self.workspace.is_sheet_table_outdated(table);
        let tool = &mut self.frame.sheet_tool;
        tool.select_dimension(None);
        tool.table.select(Some(table.to_owned()), is_outdated);
    }

    fn update_table(&mut self, name: &str) -> Result<(), String> {
        let updated = self.workspace.update_sheet_table(name);
        let count = updated.map_err(|cause| cause.to_string())?;
        let tool = &mut self.frame.sheet_tool.table;
        tool.select(Some(name.to_owned()), false);
        self.status_message = format!("Updated {count} tables");
        self.sync_display_from_workspace().map(drop)
    }

    fn turn_table(&mut self, name: &str, clockwise: bool) -> Result<(), String> {
        let missing = || format!("Table {name:?}: expected a table of the active sheet");
        let mut table = self.sheet_table(name).cloned().ok_or_else(missing)?;
        table.rotate_by(if clockwise { 90 } else { -90 });
        self.change_table(&table)
    }
}

/// The bytes of the exported file.
fn export_contents(export: &GuiTableExport) -> Result<Vec<u8>, String> {
    let lines = export_lines(export);
    if lines.iter().any(Vec::is_empty) {
        return Err("Table export: no column is chosen, expected one or more columns".into());
    }
    let options = &export.options;
    match export.format {
        Format::Workbook => workbook::contents(&lines, options, workbook::PLAIN),
        Format::MacroWorkbook => workbook::contents(&lines, options, workbook::WITH_MACROS),
        Format::TabText => Ok(separated(&lines, '\t')),
        Format::CommaText => Ok(separated(&lines, ',')),
        Format::OldWorkbook => {
            let path = &export.path;
            Err(format!(
                "Table export {path:?}: a workbook of Excel 97-2003 is not supported, expected a \
                 file of type .xlsx, .xlsm, .txt, or .csv"
            ))
        }
    }
}

/// The title, the headings, and the visible rows. Each line has one cell for each chosen column.
fn export_lines(export: &GuiTableExport) -> Vec<Vec<&str>> {
    let (table, options) = (&export.table, &export.options);
    let labels = table.column_labels();
    let goes_out = |index: &usize| !options.left_out.contains(&labels[*index]);
    let columns: Vec<usize> = (0..labels.len()).filter(goes_out).collect();
    let first = |index: &usize| columns.first() == Some(index);
    let title = |index: &usize| if first(index) { &*table.title } else { "" };
    let heading = |index: &usize| table.columns[*index].heading.as_str();
    let mut lines: Vec<Vec<&str>> = Vec::new();
    if options.includes_title {
        lines.push(columns.iter().map(title).collect());
    }
    lines.push(columns.iter().map(heading).collect());
    let visible = table.rows.iter().filter(|row| row.visible);
    lines.extend(visible.map(|row| {
        let cell = |index: &usize| row.cells.get(*index).map_or("", String::as_str);
        columns.iter().map(cell).collect()
    }));
    lines
}

#[cfg(test)]
#[path = "table_editor_tests.rs"]
mod tests;
