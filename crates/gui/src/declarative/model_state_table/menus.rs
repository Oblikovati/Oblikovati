// SPDX-License-Identifier: GPL-2.0-only
//! The menus of a row number, of a column head, and of a cell (#4429).

use super::OpenTable;
use super::columns::ColumnKey;
use crate::accessible_controls::AccessibleControls;
use imgui::{MouseButton, Ui};
use oblikovati_api::wire::ModelStateTableRowRef;

/// The part of the table below the pointer.
pub(super) enum MenuPlace<'a> {
    Row(&'a ModelStateTableRowRef),
    Column(&'a ColumnKey),
    Cell(&'a ModelStateTableRowRef, &'a ColumnKey),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MenuCommand {
    InsertRow,
    DeleteRow,
    DeleteColumn,
    /// The model states have no such function; the row shows that it is not available.
    None,
}

type MenuRows = &'static [(&'static str, MenuCommand)];

const ROW_MENU: MenuRows = &[
    ("Insert Row", MenuCommand::InsertRow),
    ("Delete Row", MenuCommand::DeleteRow),
    ("Set As Default Row", MenuCommand::None),
    ("Specify Parameter Range", MenuCommand::None),
    ("Delete Column", MenuCommand::None),
    ("Custom Parameter Column", MenuCommand::None),
];
const COLUMN_MENU: MenuRows = &[
    ("Delete Column", MenuCommand::DeleteColumn),
    ("Key", MenuCommand::None),
    ("Custom Parameter Column", MenuCommand::None),
    ("Specify Range for Column", MenuCommand::None),
    ("Specify Increment for Column", MenuCommand::None),
    ("File Name Column", MenuCommand::None),
    ("Appearance Column", MenuCommand::None),
    ("Material Column", MenuCommand::None),
];
const CELL_MENU: MenuRows = &[
    ("Insert Row", MenuCommand::InsertRow),
    ("Delete Row", MenuCommand::DeleteRow),
    ("Delete Column", MenuCommand::DeleteColumn),
    ("Set As Default Row", MenuCommand::None),
    ("Compare Cell to Base Row", MenuCommand::None),
    ("Custom Parameter Cell", MenuCommand::None),
    ("Specify Range for Cell", MenuCommand::None),
    ("Specify Increment for Cell", MenuCommand::None),
];

impl MenuPlace<'_> {
    fn rows(&self) -> MenuRows {
        match self {
            Self::Row(_) => ROW_MENU,
            Self::Column(_) => COLUMN_MENU,
            Self::Cell(..) => CELL_MENU,
        }
    }

    fn row(&self) -> Option<&ModelStateTableRowRef> {
        match self {
            Self::Row(row) | Self::Cell(row, _) => Some(row),
            Self::Column(_) => None,
        }
    }

    fn column(&self) -> Option<&ColumnKey> {
        match self {
            Self::Column(column) | Self::Cell(_, column) => Some(column),
            Self::Row(_) => None,
        }
    }
}

impl OpenTable {
    /// The menu of the last item, after a click with the right button.
    pub(super) fn item_menu(&mut self, ui: &Ui, place: &MenuPlace<'_>) {
        const MENU: &str = "##table-menu";
        if ui.is_item_hovered() && ui.is_mouse_clicked(MouseButton::Right) {
            ui.open_popup(MENU);
        }
        let Some(_menu) = ui.popup_menu(MENU) else {
            return;
        };
        self.had_menu = true;
        for (label, command) in place.rows() {
            let is_free = self.is_available(*command, place);
            if ui.menu_row_config(label).enabled(is_free).build() {
                self.run(*command, place);
            }
        }
    }

    fn is_available(&self, command: MenuCommand, place: &MenuPlace<'_>) -> bool {
        match command {
            MenuCommand::None => false,
            MenuCommand::DeleteRow => {
                let can_delete = place.row().is_some_and(|row| self.draft.can_delete(row));
                self.has_document_rows && can_delete
            }
            MenuCommand::InsertRow => self.has_document_rows,
            MenuCommand::DeleteColumn => true,
        }
    }

    fn run(&mut self, command: MenuCommand, place: &MenuPlace<'_>) {
        self.commit_edit();
        match (command, place.row(), place.column()) {
            (MenuCommand::InsertRow, Some(row), _) => self.draft.insert_after(row),
            (MenuCommand::DeleteRow, Some(row), _) => self.draft.delete_row(row),
            (MenuCommand::DeleteColumn, _, Some(column)) => self.draft.remove_column(column),
            _ => {}
        }
        self.needs_check = true;
    }
}
