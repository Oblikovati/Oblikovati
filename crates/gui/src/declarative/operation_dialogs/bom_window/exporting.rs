// SPDX-License-Identifier: GPL-2.0-only
//! The export of a view: which view, and then the file. Also the files of the customization.

use super::dialogs::{Dialog, Step, Turn};
use super::{GuiBillAction, GuiBillExport, GuiBillExportOptions, GuiBillFormat, GuiBillWindow};
use crate::accessible_controls::AccessibleControls;
use crate::application::document_saving::folder_browser::{
    DialogEnd, DialogEscape, dialog_buttons,
};
use crate::declarative::addin_panels::file_dialog::FileChoice;
use crate::declarative::operation_dialogs::export_options::{ExportOptions, ExportSource};
use crate::declarative::operation_dialogs::rows::{button, pick, radio};
use imgui::Ui;
use oblikovati_api::wire::ShowFileDialogArgs;
use oblikovati_command_core::{BillTable, BillView};

const FORMATS: [GuiBillFormat; 3] = [
    GuiBillFormat::Workbook,
    GuiBillFormat::TabText,
    GuiBillFormat::CommaText,
];
/// One row for each entry of [`FORMATS`].
const FILTER: &str = "Spreadsheet Workbook (*.xlsx)|*.xlsx|Tab-Delimited Text (*.txt)|*.txt|\
CSV (Comma delimited) (*.csv)|*.csv";
const XML: &str = "XML Files (*.xml)|*.xml";

/// Only an enabled view has rows to export.
pub(super) fn views(table: &BillTable) -> Vec<BillView> {
    let numbered = [BillView::Structured, BillView::PartsOnly].into_iter();
    let enabled = numbered.filter(|view| table.settings_of(*view).enabled);
    enabled.collect()
}

pub(super) struct ExportView {
    views: Vec<BillView>,
    chosen: usize,
}

impl ExportView {
    /// The shown view is the first choice.
    pub(super) fn new(table: &BillTable) -> Self {
        let views = views(table);
        let shown = views.iter().position(|view| *view == table.view);
        Self {
            views,
            chosen: shown.unwrap_or_default(),
        }
    }

    pub(super) fn draw(&mut self, ui: &Ui, turn: &Turn, escape: &mut DialogEscape) -> Step {
        let names: Vec<_> = self.views.iter().map(|view| view.label()).collect();
        let _ = pick(ui, "View to Export", &mut self.chosen, &names);
        let view = self.views[self.chosen];
        levels(ui, &turn.bill.table, view);
        match dialog_buttons(ui, "OK", true, false, escape) {
            Some(DialogEnd::Accepted) => {
                let save = SaveTable::new(turn.bill, view);
                Step::Next(Dialog::SaveTable(Box::new(save)))
            }
            Some(DialogEnd::Cancelled) => Step::Done,
            None => Step::Stay,
        }
    }
}

/// The Level of the view decides which components are in the file; Parts Only has no levels.
fn levels(ui: &Ui, table: &BillTable, view: BillView) {
    let has_levels = view == BillView::Structured;
    let all = has_levels && table.settings_of(view).all_levels;
    let _ = radio(ui, "Export all levels", all, all);
    let first = has_levels && !all;
    let _ = radio(ui, "First level children only", first, first);
}

/// The BOM Export window.
pub(super) struct SaveTable {
    view: BillView,
    spec: ShowFileDialogArgs,
    files: FileChoice,
    options: Option<ExportOptions>,
    options_are_new: bool,
}

impl SaveTable {
    fn new(bill: &GuiBillWindow, view: BillView) -> Self {
        let spec = file_window(bill, true, FILTER);
        Self {
            view,
            files: FileChoice::new(&spec),
            spec,
            options: None,
            options_are_new: false,
        }
    }

    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        turn: &mut Turn,
        options: &mut GuiBillExportOptions,
    ) -> Step {
        let entered = self.files.fields(ui, &self.spec);
        let format = FORMATS[self.files.file_type()];
        self.table_name(ui, format, options);
        self.draw_options(ui, turn, format, options);
        let Some(paths) = self.files.buttons(ui, &self.spec, entered) else {
            return Step::Stay;
        };
        if let Some(path) = paths.into_iter().next() {
            turn.actions.push(self.build_export(format, path, options));
        }
        Step::Done
    }

    fn build_export(
        &self,
        format: GuiBillFormat,
        path: String,
        options: &GuiBillExportOptions,
    ) -> GuiBillAction {
        GuiBillAction::Export(Box::new(GuiBillExport {
            view: self.view,
            format,
            path,
            options: options.clone(),
        }))
    }

    fn table_name(&mut self, ui: &Ui, format: GuiBillFormat, options: &mut GuiBillExportOptions) {
        let has_table = format == GuiBillFormat::Workbook;
        ui.align_text_to_frame_padding();
        ui.plain_text("Table Name");
        ui.same_line_with_pos(110.);
        ui.set_next_item_width(260.);
        let disabled = ui.begin_disabled(!has_table);
        let _ = ui
            .input_text("##bom-table-name", &mut options.table_name)
            .build();
        crate::accessibility::record_input(ui, "Table Name", &options.table_name, has_table);
        drop(disabled);
        ui.same_line();
        if button(ui, "Options", true) {
            self.options = Some(ExportOptions::new(options));
            self.options_are_new = true;
        }
    }

    fn draw_options(
        &mut self,
        ui: &Ui,
        turn: &Turn,
        format: GuiBillFormat,
        options: &mut GuiBillExportOptions,
    ) {
        let is_new = std::mem::take(&mut self.options_are_new);
        let Some(open) = &mut self.options else {
            return;
        };
        let source = export_source(turn.bill);
        let is_workbook = format == GuiBillFormat::Workbook;
        if open.draw(ui, &source, is_workbook, is_new, options) {
            self.options = None;
        }
    }
}

/// Each column of Parts Only, and the columns that the user added.
fn export_source(bill: &GuiBillWindow) -> ExportSource<'_> {
    let own = BillView::PartsOnly.columns().iter().copied();
    let custom = bill.table.custom.iter().map(|(name, _)| name.as_str());
    ExportSource {
        title: "BOM Export Options",
        columns: own.chain(custom).map(str::to_owned).collect(),
        has_title: false,
        folder: &bill.folder,
    }
}

/// The chooser of the XML file with the settings and the columns.
pub(super) struct CustomizationFile {
    spec: ShowFileDialogArgs,
    files: FileChoice,
}

impl CustomizationFile {
    pub(super) fn new(bill: &GuiBillWindow, save: bool) -> Self {
        let spec = file_window(bill, save, XML);
        Self {
            files: FileChoice::new(&spec),
            spec,
        }
    }

    pub(super) fn title(&self) -> &'static str {
        match self.spec.save {
            true => "Export BOM Customization",
            false => "Import BOM Customization",
        }
    }

    pub(super) fn draw(&mut self, ui: &Ui, turn: &mut Turn) -> Step {
        let entered = self.files.fields(ui, &self.spec);
        let Some(paths) = self.files.buttons(ui, &self.spec, entered) else {
            return Step::Stay;
        };
        let action = paths.into_iter().next().map(|path| match self.spec.save {
            true => GuiBillAction::SaveCustomization(path),
            false => GuiBillAction::LoadCustomization(path),
        });
        turn.actions.extend(action);
        Step::Done
    }
}

fn file_window(bill: &GuiBillWindow, save: bool, filter: &str) -> ShowFileDialogArgs {
    ShowFileDialogArgs {
        save,
        filter: filter.into(),
        initial_dir: bill.folder.clone(),
        ..Default::default()
    }
}
