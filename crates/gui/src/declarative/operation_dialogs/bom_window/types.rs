// SPDX-License-Identifier: GPL-2.0-only
//! What the host and the Bill of Materials window tell each other.

use oblikovati_command_core::{BillChange, BillTable, BillView};
use std::{collections::BTreeSet, sync::Arc};

/// The open window of one assembly.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiBillWindow {
    /// The shown view. A new table is a new `Arc`; the window measures its columns only then.
    pub table: Arc<BillTable>,
    pub notice: Option<GuiBillNotice>,
    /// The folder where a file window starts.
    pub folder: String,
}

/// Why the host did not do the last action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiBillNotice {
    pub title: String,
    pub text: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiBillFormat {
    #[default]
    Workbook,
    TabText,
    CommaText,
}

/// What the user chose in BOM Export Options.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiBillExportOptions {
    /// The columns that do not go into the file.
    pub left_out: BTreeSet<String>,
    /// The title of the table is the first line of the file.
    pub includes_title: bool,
    pub table_name: String,
    pub formats_cells: bool,
    pub forces_text: bool,
    pub fits_columns: bool,
    pub starting_cell: String,
    /// A workbook to start from; empty for none.
    pub template: String,
}

impl Default for GuiBillExportOptions {
    fn default() -> Self {
        Self {
            left_out: BTreeSet::new(),
            includes_title: false,
            table_name: "BOM".into(),
            formats_cells: false,
            forces_text: false,
            fits_columns: false,
            starting_cell: "A1".into(),
            template: String::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiBillExport {
    pub view: BillView,
    pub format: GuiBillFormat,
    pub path: String,
    pub options: GuiBillExportOptions,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiBillAction {
    Show(BillView),
    Change(BillChange),
    Export(Box<GuiBillExport>),
    /// Write the settings and the columns to an XML file.
    SaveCustomization(String),
    LoadCustomization(String),
    DismissNotice,
    Close,
}
