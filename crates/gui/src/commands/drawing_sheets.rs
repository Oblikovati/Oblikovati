// SPDX-License-Identifier: GPL-2.0-only
//! GUI shell actions for creating, navigating, copying, and deleting drawing sheets.
/// Actions dispatched by drawing sheet ribbon, browser, shortcut, and dialog controls.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiDrawingSheetAction {
    NewSheet { drawing: u64 },
    Activate { drawing: u64, sheet_index: usize },
    PreviousSheet { drawing: u64 },
    NextSheet { drawing: u64 },
    DeleteSheet { drawing: u64, sheet_index: usize },
    CopySheet { drawing: u64, sheet_index: usize },
    PasteSheet { drawing: u64 },
}
