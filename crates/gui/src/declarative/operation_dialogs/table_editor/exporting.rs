// SPDX-License-Identifier: GPL-2.0-only
//! Export Table: the file, its type, and the options of the export.

use super::fields::text;
use super::{GuiTableAction, GuiTableExport, GuiTableFormat, Table};
use crate::GuiBillExportOptions;
use crate::declarative::addin_panels::file_dialog::FileChoice;
use crate::declarative::operation_dialogs::export_options::{ExportOptions, ExportSource};
use crate::declarative::operation_dialogs::rows::button;
use imgui::Ui;
use oblikovati_api::wire::ShowFileDialogArgs;

/// One row for each entry of [`GuiTableFormat::ALL`].
const FILTER: &str = "Excel Workbook (*.xlsx)|*.xlsx|\
Excel Macro-Enabled Workbook (*.xlsm)|*.xlsm|Excel 97-2003 Workbook (*.xls)|*.xls|\
Text File (Tab delimited) (*.txt)|*.txt|CSV (Comma delimited) (*.csv)|*.csv";

pub(super) struct ExportTable {
    spec: ShowFileDialogArgs,
    files: FileChoice,
    options: GuiBillExportOptions,
    open_options: Option<ExportOptions>,
    options_are_new: bool,
}

impl ExportTable {
    pub(super) fn new(table: &Table, folder: &str) -> Self {
        let spec = ShowFileDialogArgs {
            save: true,
            filter: FILTER.into(),
            initial_dir: folder.into(),
            ..Default::default()
        };
        Self {
            files: FileChoice::new(&spec),
            spec,
            options: GuiBillExportOptions {
                table_name: table.name.clone(),
                includes_title: table.show_title,
                ..Default::default()
            },
            open_options: None,
            options_are_new: false,
        }
    }

    /// A result closes the dialog.
    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        table: &Table,
        asked: &mut Vec<GuiTableAction>,
    ) -> Option<()> {
        let entered = self.files.fields(ui, &self.spec);
        let format = GuiTableFormat::ALL[self.files.file_type()];
        self.draw_workbook_options(ui, table, format.is_workbook());
        let paths = self.files.buttons(ui, &self.spec, entered)?;
        if let Some(path) = paths.into_iter().next() {
            asked.push(self.export_action(table, format, path));
        }
        Some(())
    }

    fn draw_workbook_options(&mut self, ui: &Ui, table: &Table, is_workbook: bool) {
        text(ui, "Table Name", &mut self.options.table_name, is_workbook);
        if button(ui, "Options...", true) {
            self.open_options = Some(ExportOptions::new(&self.options));
            self.options_are_new = true;
        }
        self.draw_options(ui, table, is_workbook);
    }

    fn export_action(&self, table: &Table, format: GuiTableFormat, path: String) -> GuiTableAction {
        GuiTableAction::Export(Box::new(GuiTableExport {
            table: table.clone(),
            format,
            path,
            options: self.options.clone(),
        }))
    }

    fn draw_options(&mut self, ui: &Ui, table: &Table, is_workbook: bool) {
        let is_new = std::mem::take(&mut self.options_are_new);
        let Some(open) = &mut self.open_options else {
            return;
        };
        let source = ExportSource {
            title: "Export Options",
            columns: table.column_labels(),
            has_title: true,
            folder: &self.spec.initial_dir,
        };
        if open.draw(ui, &source, is_workbook, is_new, &mut self.options) {
            self.open_options = None;
        }
    }
}
