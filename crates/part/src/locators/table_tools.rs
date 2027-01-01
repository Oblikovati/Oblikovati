// SPDX-License-Identifier: GPL-2.0-only
//! The tools of a table in a panel: a sequence by a column, and a file (#4405).

use super::{
    panel::{button, section},
    table_rows::number_of,
};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue};
use std::cmp::Ordering;

const FILE: &str = "file";
const REPLACE: &str = "replace";
const SAVE: &str = "save";

/// The title of the column, and whether the largest value is the first one.
pub(super) type TableOrder = Option<(String, bool)>;

/// What the user chose for the sequence and the file of a table.
#[derive(Default)]
pub(super) struct TableTools {
    pub(super) order: TableOrder,
    file: String,
    /// The file that the user permits to replace with a second click.
    replaced: String,
}

impl TableTools {
    /// Read a changed field of the panel. A click on a title gives its name to the `table`.
    pub(super) fn take(&mut self, field: &str, value: &PanelValue, table: &str) {
        match (field, value) {
            (field, PanelValue::Choice(column)) if field == table => self.turn_order(column),
            (FILE, PanelValue::Text(path)) => self.file.clone_from(path),
            (REPLACE, PanelValue::Text(path)) => self.replaced.clone_from(path),
            _ => {}
        }
    }

    /// A second click on a title turns the sequence.
    fn turn_order(&mut self, column: &str) {
        let is_turned = match &self.order {
            Some((last, is_turned)) if last == column => !is_turned,
            _ => false,
        };
        self.order = Some((column.to_owned(), is_turned));
    }

    /// Put the rows in the sequence of the chosen column. Equal rows keep their places.
    pub(super) fn sort<'a, Row>(
        &self,
        mut columns: impl Iterator<Item = &'a str>,
        rows: &mut [Row],
        text: impl Fn(&Row, usize) -> &str,
    ) {
        let Some((column, is_turned)) = &self.order else {
            return;
        };
        if let Some(index) = columns.position(|it| it == column) {
            rows.sort_by(|a, b| compared(text(a, index), text(b, index), *is_turned));
        }
    }

    pub(super) fn file_section(&self) -> PanelSection {
        let file = PanelControlSpec::TextInput {
            id: FILE.into(),
            label: "CSV File".into(),
            value: self.file.clone(),
            required: false,
        };
        let is_known = !self.file.is_empty() && self.file == self.replaced;
        let save = if is_known { "Replace" } else { "Save" };
        let save = button(SAVE, save, !self.file.trim().is_empty());
        section("file", "Export", vec![file, save])
    }
}

/// Numbers by their size and texts by their letters. A cell without a number is after all numbers,
/// also when the largest one is the first.
fn compared(a: &str, b: &str, is_turned: bool) -> Ordering {
    let turned = |order: Ordering| if is_turned { order.reverse() } else { order };
    match (number_of(a), number_of(b)) {
        (Some(a), Some(b)) => turned(a.total_cmp(&b)),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => turned(a.cmp(b)),
    }
}
