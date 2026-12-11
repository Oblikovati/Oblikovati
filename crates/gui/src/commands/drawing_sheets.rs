// SPDX-License-Identifier: GPL-2.0-only
//! GUI shell actions for creating, editing, navigating, copying, deleting, and formatting drawing sheets.
use oblikovati_api::types::{SheetOrientation, SheetSize, TitleBlockLocation};

/// Editable properties submitted from the Edit Sheet modal dialog.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingSheetEditRequest {
    pub drawing: u64,
    pub sheet_index: usize,
    pub name: String,
    pub size: SheetSize,
    pub size_preset: String,
    pub orientation: SheetOrientation,
    pub width_mm: f64,
    pub height_mm: f64,
    pub revision: String,
    pub title_block_at: TitleBlockLocation,
    pub exclude_from_count: bool,
    pub exclude_from_printing: bool,
}

/// Actions dispatched by drawing sheet ribbon, browser, shortcut, and dialog controls.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiDrawingSheetAction {
    NewSheet {
        drawing: u64,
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
    EditSheet(Box<GuiDrawingSheetEditRequest>),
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
    CreateSheetFormat {
        drawing: u64,
        sheet_index: usize,
        name: String,
        fit_views_to_sheet: bool,
    },
}

impl GuiDrawingSheetAction {
    pub(crate) fn enabled(&self, state: &crate::GuiCommandState) -> bool {
        let drawing = match self {
            Self::NewSheet { drawing }
            | Self::Activate { drawing, .. }
            | Self::PreviousSheet { drawing }
            | Self::NextSheet { drawing }
            | Self::DeleteSheet { drawing, .. }
            | Self::CopySheet { drawing, .. }
            | Self::PasteSheet { drawing }
            | Self::CreateSheetFormat { drawing, .. } => *drawing,
            Self::EditSheet(request) => request.drawing,
        };
        state.document == Some(drawing)
            && !state.transaction_open
            && state.document_type == Some(oblikovati_api::types::DOCUMENT_DRAWING)
    }
}
