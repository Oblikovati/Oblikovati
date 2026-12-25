// SPDX-License-Identifier: GPL-2.0-only
//! The one dialog that is in front of the Table Editor.

use super::columns::{ColumnOrder, ColumnWidth};
use super::exporting::ExportTable;
use super::format::FormatColumn;
use super::layout::Layout;
use super::sorting::Sorting;
use super::{GuiTableAction, Table};
use crate::application::document_saving::folder_browser::{
    DialogEnd, DialogEscape, dialog_buttons,
};
use crate::declarative::operation_dialogs::modal_frame::{ModalFrame, withdraw};
use imgui::Ui;

pub(super) enum Dialog {
    Layout(Box<Layout>),
    Columns(Box<ColumnOrder>),
    Format(Box<FormatColumn>),
    Width(ColumnWidth),
    Sort(Sorting),
    Export(Box<ExportTable>),
}

impl Dialog {
    pub(super) fn layout(table: &Table) -> Self {
        Self::Layout(Box::new(Layout::new(table)))
    }

    pub(super) fn columns(table: &Table) -> Self {
        Self::Columns(Box::new(ColumnOrder::new(table)))
    }

    /// `None` when the table has no such column.
    pub(super) fn format(table: &Table, column: usize) -> Option<Self> {
        let format = FormatColumn::new(column, table.columns.get(column)?);
        Some(Self::Format(Box::new(format)))
    }

    /// `None` when the table has no such column.
    pub(super) fn width(table: &Table, column: usize) -> Option<Self> {
        let width = ColumnWidth::new(column, table.columns.get(column)?);
        Some(Self::Width(width))
    }

    pub(super) fn sort(table: &Table) -> Self {
        Self::Sort(Sorting::new(table))
    }

    pub(super) fn export(table: &Table, folder: &str) -> Self {
        Self::Export(Box::new(ExportTable::new(table, folder)))
    }

    fn title(&self) -> &'static str {
        match self {
            Self::Layout(_) => "Table Layout",
            Self::Columns(_) => "Column Chooser",
            Self::Format(_) => "Format Column",
            Self::Width(_) => "Column Width",
            Self::Sort(_) => "Sort Table",
            Self::Export(_) => "Export Table",
        }
    }

    fn size(&self) -> [f32; 2] {
        match self {
            Self::Layout(_) => [460., 480.],
            Self::Columns(_) => [380., 340.],
            Self::Format(_) => [460., 480.],
            Self::Width(_) => [380., 130.],
            Self::Sort(_) => [420., 290.],
            Self::Export(_) => [900., 620.],
        }
    }

    /// A result closes the dialog.
    fn draw(
        &mut self,
        ui: &Ui,
        table: &mut Table,
        asked: &mut Vec<GuiTableAction>,
        escape: &mut DialogEscape,
    ) -> Option<()> {
        if let Self::Export(it) = self {
            return it.draw(ui, table, asked);
        }
        let is_ready = self.fields(ui);
        if dialog_buttons(ui, "OK", is_ready, false, escape)? == DialogEnd::Accepted {
            self.change(table);
        }
        Some(())
    }

    /// Draw the controls; false when a value of them is not valid.
    fn fields(&mut self, ui: &Ui) -> bool {
        match self {
            Self::Layout(it) => return it.fields(ui),
            Self::Format(it) => return it.fields(ui),
            Self::Width(it) => return it.fields(ui),
            Self::Columns(it) => it.fields(ui),
            Self::Sort(it) => it.fields(ui),
            Self::Export(_) => {}
        }
        true
    }

    /// OK writes the values of the dialog into the copy of the editor.
    fn change(&mut self, table: &mut Table) {
        match self {
            Self::Layout(it) => it.change(table),
            Self::Columns(it) => it.change(table),
            Self::Format(it) => it.change(table),
            Self::Width(it) => it.change(table),
            Self::Sort(it) => it.change(table),
            Self::Export(_) => {}
        }
    }
}

#[derive(Default)]
pub(super) struct DialogHost {
    open: Option<Dialog>,
    is_new: bool,
    escape: DialogEscape,
}

impl DialogHost {
    pub(super) fn show(&mut self, dialog: Option<Dialog>) {
        if dialog.is_some() {
            *self = Self {
                open: dialog,
                is_new: true,
                escape: DialogEscape::default(),
            };
        }
    }

    /// The host closed the editor, thus its dialog goes too.
    pub(super) fn close(&mut self, ui: &Ui) {
        if let Some(dialog) = self.open.take() {
            withdraw(ui, dialog.title());
        }
    }

    pub(super) fn draw(&mut self, ui: &Ui, table: &mut Table, asked: &mut Vec<GuiTableAction>) {
        let is_new = std::mem::take(&mut self.is_new);
        let Some(dialog) = &mut self.open else {
            return;
        };
        let frame = ModalFrame {
            title: dialog.title(),
            size: dialog.size(),
            is_new,
        };
        let escape = &mut self.escape;
        if frame
            .draw(ui, || dialog.draw(ui, table, asked, escape))
            .is_some()
        {
            self.open = None;
        }
    }
}
