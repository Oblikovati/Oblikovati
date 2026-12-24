// SPDX-License-Identifier: GPL-2.0-only
//! BOM Export Options: the columns of the file, and how a workbook looks.

use super::dialogs::{Frame, Step};
use super::exporting::file_window;
use super::fields::check;
use super::{GuiBillExportOptions, GuiBillFormat, GuiBillWindow};
use crate::application::document_saving::folder_browser::{
    DialogEnd, DialogEscape, dialog_buttons,
};
use crate::declarative::addin_panels::file_dialog::FileChoice;
use crate::declarative::operation_dialogs::rows::{button, input};
use imgui::Ui;
use oblikovati_api::wire::ShowFileDialogArgs;
use oblikovati_command_core::BillView;

const TITLE: &str = "BOM Export Options";
const SIZE: [f32; 2] = [440., 540.];
const TEMPLATE_TITLE: &str = "Choose a Template Workbook";
const WORKBOOKS: &str = "Spreadsheet Workbook (*.xlsx)|*.xlsx";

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
        bill: &GuiBillWindow,
        format: GuiBillFormat,
        is_new: bool,
        options: &mut GuiBillExportOptions,
    ) -> bool {
        let frame = Frame {
            title: TITLE,
            size: SIZE,
            is_new,
        };
        let step = frame.draw(ui, || {
            self.columns(ui, bill);
            ui.separator();
            self.workbook(ui, bill, format == GuiBillFormat::Workbook);
            match dialog_buttons(ui, "OK", true, false, &mut self.escape) {
                Some(DialogEnd::Accepted) => options.clone_from(&self.draft),
                Some(DialogEnd::Cancelled) => {}
                None => return Step::Stay,
            }
            Step::Done
        });
        matches!(step, Some(Step::Done))
    }

    fn columns(&mut self, ui: &Ui, bill: &GuiBillWindow) {
        let own = BillView::PartsOnly.columns().iter().copied();
        let custom = bill.table.custom.iter().map(|(name, _)| name.as_str());
        for name in own.chain(custom) {
            let mut goes_out = !self.draft.left_out.contains(name);
            check(ui, name, &mut goes_out, true);
            let _ = match goes_out {
                true => self.draft.left_out.remove(name),
                false => self.draft.left_out.insert(name.to_owned()),
            };
        }
    }

    fn workbook(&mut self, ui: &Ui, bill: &GuiBillWindow, enabled: bool) {
        let draft = &mut self.draft;
        check(
            ui,
            "Apply cell formatting",
            &mut draft.formats_cells,
            enabled,
        );
        check(ui, "Force cell to Text", &mut draft.forces_text, enabled);
        check(ui, "Autofit column width", &mut draft.fits_columns, enabled);
        input(ui, "Starting cell", &mut draft.starting_cell, enabled);
        input(ui, "Template", &mut draft.template, enabled);
        let is_new = button(ui, "Browse...", enabled);
        if is_new {
            let spec = file_window(bill, false, WORKBOOKS);
            let files = FileChoice::new(&spec);
            self.template = Some((spec, files));
        }
        self.choose_template(ui, is_new);
    }

    fn choose_template(&mut self, ui: &Ui, is_new: bool) {
        let Some((spec, files)) = &mut self.template else {
            return;
        };
        let frame = Frame {
            title: TEMPLATE_TITLE,
            size: [900., 560.],
            is_new,
        };
        let mut chosen = Vec::new();
        let step = frame.draw(ui, || {
            let entered = files.fields(ui, spec);
            let Some(paths) = files.buttons(ui, spec, entered) else {
                return Step::Stay;
            };
            chosen = paths;
            Step::Done
        });
        if let Some(path) = chosen.into_iter().next() {
            self.draft.template = path;
        }
        if matches!(step, Some(Step::Done)) {
            self.template = None;
        }
    }
}
