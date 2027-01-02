// SPDX-License-Identifier: GPL-2.0-only
//! The options of an export: the columns of the file, and how a workbook looks.

use super::modal_frame::ModalFrame;
use super::rows::{button, check, input};
use crate::GuiBillExportOptions;
use crate::application::document_saving::folder_browser::{
    DialogEnd, DialogEscape, dialog_buttons,
};
use crate::declarative::addin_panels::file_dialog::FileChoice;
use imgui::Ui;
use oblikovati_api::wire::ShowFileDialogArgs;

const SIZE: [f32; 2] = [440., 540.];
const TEMPLATE_TITLE: &str = "Choose a Template Workbook";
const WORKBOOKS: &str = "Spreadsheet Workbook (*.xlsx)|*.xlsx";

/// The table that goes into the file.
pub(super) struct ExportSource<'a> {
    pub title: &'a str,
    /// All columns, in the order of the table.
    pub columns: Vec<String>,
    /// The table has a title that can go into the file.
    pub has_title: bool,
    /// The folder where the window for a template starts.
    pub folder: &'a str,
}

pub(super) struct ExportOptions {
    /// Cancel leaves the options of the export as they are.
    draft: GuiBillExportOptions,
    escape: DialogEscape,
    template: Option<(ShowFileDialogArgs, FileChoice)>,
}

impl ExportOptions {
    pub(super) fn new(options: &GuiBillExportOptions) -> Self {
        Self {
            draft: options.clone(),
            escape: DialogEscape::default(),
            template: None,
        }
    }

    /// True when the user left the dialog.
    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        source: &ExportSource,
        is_workbook: bool,
        is_new: bool,
        options: &mut GuiBillExportOptions,
    ) -> bool {
        let frame = ModalFrame {
            title: source.title,
            size: SIZE,
            is_new,
        };
        let end = frame.draw(ui, || self.draw_body(ui, source, is_workbook));
        if end == Some(DialogEnd::Accepted) {
            options.clone_from(&self.draft);
        }
        end.is_some()
    }

    fn draw_body(
        &mut self,
        ui: &Ui,
        source: &ExportSource,
        is_workbook: bool,
    ) -> Option<DialogEnd> {
        self.columns(ui, source);
        ui.separator();
        self.workbook(ui, source.folder, is_workbook);
        dialog_buttons(ui, "OK", true, false, &mut self.escape)
    }

    fn columns(&mut self, ui: &Ui, source: &ExportSource) {
        if source.has_title {
            let includes = &mut self.draft.includes_title;
            check(ui, "Include title", includes, true);
        }
        for name in &source.columns {
            let mut goes_out = !self.draft.left_out.contains(name);
            check(ui, name, &mut goes_out, true);
            let _ = match goes_out {
                true => self.draft.left_out.remove(name),
                false => self.draft.left_out.insert(name.clone()),
            };
        }
    }

    fn workbook(&mut self, ui: &Ui, folder: &str, enabled: bool) {
        let d = &mut self.draft;
        check(ui, "Apply cell formatting", &mut d.formats_cells, enabled);
        check(ui, "Force cell to Text", &mut d.forces_text, enabled);
        check(ui, "Autofit column width", &mut d.fits_columns, enabled);
        input(ui, "Starting cell", &mut d.starting_cell, enabled);
        input(ui, "Template", &mut d.template, enabled);
        let is_new = button(ui, "Browse...", enabled);
        if is_new {
            self.open_template_browser(folder);
        }
        self.choose_template(ui, is_new);
    }

    fn open_template_browser(&mut self, folder: &str) {
        let spec = ShowFileDialogArgs {
            filter: WORKBOOKS.into(),
            initial_dir: folder.into(),
            ..Default::default()
        };
        let files = FileChoice::new(&spec);
        self.template = Some((spec, files));
    }

    fn choose_template(&mut self, ui: &Ui, is_new: bool) {
        let Some((spec, files)) = &mut self.template else {
            return;
        };
        let frame = ModalFrame {
            title: TEMPLATE_TITLE,
            size: [900., 560.],
            is_new,
        };
        let chosen = frame.draw(ui, || {
            let entered = files.fields(ui, spec);
            files.buttons(ui, spec, entered)
        });
        if let Some(paths) = chosen {
            self.template = None;
            if let Some(path) = paths.into_iter().next() {
                self.draft.template = path;
            }
        }
    }
}
