// SPDX-License-Identifier: GPL-2.0-only
//! What the host and the Table Editor tell each other.

use crate::GuiBillExportOptions;
use crate::declarative::view_models::drawing::GuiDrawingGeneralTableDefinition as Table;
use std::sync::Arc;

/// The open editor of one table of a sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiTableEditor {
    /// The table as the sheet has it. The editor keeps the changes of the user until Apply.
    pub table: Arc<Table>,
    /// The folder where a file window starts.
    pub folder: String,
}

/// The file of an exported table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiTableFormat {
    #[default]
    Workbook,
    MacroWorkbook,
    OldWorkbook,
    TabText,
    CommaText,
}

impl GuiTableFormat {
    pub const ALL: [Self; 5] = [
        Self::Workbook,
        Self::MacroWorkbook,
        Self::OldWorkbook,
        Self::TabText,
        Self::CommaText,
    ];

    /// A workbook has a named table and cells with a look; a text file has only text.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GuiTableFormat;
    /// assert!(GuiTableFormat::Workbook.is_workbook());
    /// assert!(!GuiTableFormat::CommaText.is_workbook());
    /// ```
    pub const fn is_workbook(self) -> bool {
        matches!(
            self,
            Self::Workbook | Self::MacroWorkbook | Self::OldWorkbook
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuiTableExport {
    pub table: Table,
    pub format: GuiTableFormat,
    pub path: String,
    pub options: GuiBillExportOptions,
}

/// What the user does in the Table Editor and in the file window of a table source.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiTableAction {
    /// Put the changed table on the sheet, and keep the editor open.
    Apply(Box<Table>),
    /// Put the changed table on the sheet, and close the editor.
    Accept(Box<Table>),
    Export(Box<GuiTableExport>),
    /// The file for a new table; `None` when the user cancelled the file window.
    Source(Option<String>),
    Close,
}
