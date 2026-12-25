// SPDX-License-Identifier: GPL-2.0-only
//! The one dialog that is in front of the Bill of Materials window, and the notice of the host.

use super::column_choice::ColumnChoice;
use super::custom_columns::CustomColumns;
use super::exporting::{CustomizationFile, ExportView, SaveTable};
use super::renumber::Renumber;
use super::sorting::Sorting;
use super::view_properties::ViewProperties;
use super::{GuiBillAction, GuiBillExportOptions, GuiBillNotice, GuiBillWindow};
use crate::accessible_controls::AccessibleControls;
use crate::application::document_saving::folder_browser::{
    DialogEnd, DialogEscape, center_dialog, dialog_buttons,
};
use imgui::Ui;
use oblikovati_command_core::{BillTable, BillView, BillViewSettings};
use std::collections::BTreeSet;

const HELP: &str = "Model Data shows each component that is in the assembly.\n\n\
Structured shows the levels of the assembly. Parts Only adds the quantities of all levels.\n\n\
Right-click a tab to enable or disable the view, or to change its properties. Right-click the \
head of a column to sort the rows, or to choose the columns.";

/// What a dialog can read and ask in one frame.
pub(super) struct Turn<'a> {
    pub bill: &'a GuiBillWindow,
    pub actions: &'a mut Vec<GuiBillAction>,
}

/// What follows a frame of a dialog.
pub(super) enum Step {
    Stay,
    Done,
    /// The next dialog of the same operation.
    Next(Dialog),
}

pub(super) enum Dialog {
    Properties(ViewProperties),
    Renumber(Renumber),
    Custom(CustomColumns),
    Sort(Sorting),
    Columns(ColumnChoice),
    ExportView(ExportView),
    SaveTable(Box<SaveTable>),
    Customization(Box<CustomizationFile>),
    Help,
}

impl Dialog {
    pub(super) fn view_properties(view: BillView, settings: &BillViewSettings) -> Self {
        Self::Properties(ViewProperties::new(view, settings))
    }

    pub(super) fn renumber(rows: &BTreeSet<String>) -> Self {
        Self::Renumber(Renumber::new(rows))
    }

    pub(super) fn custom_columns(table: &BillTable) -> Self {
        Self::Custom(CustomColumns::new(table))
    }

    pub(super) fn sort(table: &BillTable) -> Self {
        Self::Sort(Sorting::new(table))
    }

    pub(super) fn columns(table: &BillTable) -> Self {
        Self::Columns(ColumnChoice::new(table))
    }

    pub(super) fn export_view(table: &BillTable) -> Self {
        Self::ExportView(ExportView::new(table))
    }

    pub(super) fn load_customization(bill: &GuiBillWindow) -> Self {
        Self::Customization(Box::new(CustomizationFile::new(bill, false)))
    }

    pub(super) fn save_customization(bill: &GuiBillWindow) -> Self {
        Self::Customization(Box::new(CustomizationFile::new(bill, true)))
    }

    fn title(&self) -> &'static str {
        match self {
            Self::Properties(it) => it.title(),
            Self::Renumber(_) => "Item Renumber",
            Self::Custom(_) => "Add Custom Property Columns##dialog",
            Self::Sort(_) => "Sort##dialog",
            Self::Columns(_) => "Runtime Column Customization",
            Self::ExportView(_) => "Export Bill of Materials##dialog",
            Self::SaveTable(_) => "BOM Export",
            Self::Customization(it) => it.title(),
            Self::Help => "Bill of Materials Help",
        }
    }

    fn size(&self) -> [f32; 2] {
        match self {
            Self::SaveTable(_) => [900., 620.],
            Self::Customization(_) => [900., 560.],
            Self::Custom(_) | Self::Columns(_) => [460., 380.],
            Self::Sort(_) => [380., 330.],
            _ => [380., 230.],
        }
    }

    fn draw(
        &mut self,
        ui: &Ui,
        turn: &mut Turn,
        options: &mut GuiBillExportOptions,
        escape: &mut DialogEscape,
    ) -> Step {
        match self {
            Self::ExportView(it) => return it.draw(ui, turn, escape),
            Self::SaveTable(it) => return it.draw(ui, turn, options),
            Self::Customization(it) => return it.draw(ui, turn),
            Self::Properties(it) => it.fields(ui),
            Self::Renumber(it) => it.fields(ui),
            Self::Custom(it) => it.fields(ui),
            Self::Sort(it) => it.fields(ui),
            Self::Columns(it) => it.fields(ui),
            Self::Help => ui.plain_text_wrapped(HELP),
        }
        match dialog_buttons(ui, "OK", true, false, escape) {
            Some(DialogEnd::Accepted) => turn.actions.extend(self.change(turn.bill)),
            Some(DialogEnd::Cancelled) => {}
            None => return Step::Stay,
        }
        Step::Done
    }

    /// What OK asks the host to do.
    fn change(&self, bill: &GuiBillWindow) -> Option<GuiBillAction> {
        let change = match self {
            Self::Properties(it) => it.change(),
            Self::Renumber(it) => it.change(bill.table.view),
            Self::Custom(it) => it.change(&bill.table),
            Self::Sort(it) => it.change(&bill.table),
            Self::Columns(it) => it.change(&bill.table),
            _ => return None,
        };
        Some(GuiBillAction::Change(change))
    }
}

/// The open dialog, and the export options that stay for the next export.
#[derive(Default)]
pub(super) struct DialogHost {
    open: Option<Dialog>,
    is_new: bool,
    escape: DialogEscape,
    options: GuiBillExportOptions,
    notice: Option<GuiBillNotice>,
}

impl DialogHost {
    pub(super) fn show(&mut self, dialog: Option<Dialog>) {
        if dialog.is_some() {
            self.open = dialog;
            self.is_new = true;
            self.escape = DialogEscape::default();
        }
    }

    /// The host closed the window, thus its dialog goes too.
    pub(super) fn close(&mut self) {
        self.open = None;
        self.notice = None;
    }

    pub(super) fn draw(&mut self, ui: &Ui, turn: &mut Turn) {
        self.draw_notice(ui, turn);
        let is_new = std::mem::take(&mut self.is_new);
        let Some(dialog) = &mut self.open else {
            return;
        };
        let (options, escape) = (&mut self.options, &mut self.escape);
        let frame = Frame {
            title: dialog.title(),
            size: dialog.size(),
            is_new,
        };
        let step = frame.draw(ui, || dialog.draw(ui, turn, options, escape));
        match step {
            None | Some(Step::Stay) => {}
            Some(Step::Done) => self.open = None,
            Some(Step::Next(next)) => self.show(Some(next)),
        }
    }

    fn draw_notice(&mut self, ui: &Ui, turn: &mut Turn) {
        let is_new = self.notice != turn.bill.notice;
        self.notice.clone_from(&turn.bill.notice);
        let Some(notice) = &self.notice else {
            return;
        };
        let frame = Frame {
            title: &notice.title,
            size: [380., 150.],
            is_new,
        };
        let _ = frame.draw(ui, || {
            ui.plain_text_wrapped(&notice.text);
            if !ui.push_button("OK") && !ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
                return Step::Stay;
            }
            turn.actions.push(GuiBillAction::DismissNotice);
            Step::Done
        });
    }
}

/// The frame of a modal dialog in the middle of the application.
pub(super) struct Frame<'a> {
    pub title: &'a str,
    pub size: [f32; 2],
    /// The dialog opens in this frame.
    pub is_new: bool,
}

impl Frame<'_> {
    /// Draw the contents, and close the dialog when they are done.
    pub(super) fn draw(&self, ui: &Ui, contents: impl FnOnce() -> Step) -> Option<Step> {
        let title = self.title;
        if self.is_new {
            ui.open_popup(title);
        }
        center_dialog(ui, self.size);
        let _dialog = ui.modal_dialog(title)?;
        let step = contents();
        if !matches!(step, Step::Stay) {
            ui.close_current_popup();
        }
        Some(step)
    }
}
