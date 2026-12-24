// SPDX-License-Identifier: GPL-2.0-only
//! GUI shell actions for creating, navigating, copying, and deleting drawing sheets.
/// Actions dispatched by drawing sheet ribbon, browser, shortcut, and dialog controls.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiDrawingSheetAction {
    /// Add a sheet with the paper of the active sheet, or with the paper of a named format.
    NewSheet {
        drawing: u64,
        format: Option<String>,
    },
    Activate {
        drawing: u64,
        sheet_index: usize,
    },
    PreviousSheet {
        drawing: u64,
    },
    NextSheet {
        drawing: u64,
    },
    DeleteSheet {
        drawing: u64,
        sheet_index: usize,
    },
    CopySheet {
        drawing: u64,
        sheet_index: usize,
    },
    PasteSheet {
        drawing: u64,
    },
    /// Open the panel of a sheet, to change its paper and its name.
    EditSheet {
        drawing: u64,
        sheet_index: usize,
    },
    /// Keep the paper of a sheet as a named format.
    CreateFormat {
        drawing: u64,
        sheet_index: usize,
    },
    /// Open the panel of the view with this name.
    EditView {
        drawing: u64,
        view: String,
    },
    /// Open the panel of a break of a view.
    EditBreak {
        drawing: u64,
        view: String,
    },
}
