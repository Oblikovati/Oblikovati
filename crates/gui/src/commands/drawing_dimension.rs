// SPDX-License-Identifier: GPL-2.0-only
//! GUI shell actions for creating, editing, deleting, and styling drawing general dimensions.
use crate::declarative::view_models::drawing::{
    GuiDrawingDimensionDefinition as DrawingDimensionDefinition,
    GuiDrawingDimensionStyle as DrawingDimensionStyle,
    GuiDrawingGeneralTableDefinition as DrawingGeneralTableDefinition,
    GuiDrawingLeaderTextDefinition as DrawingLeaderTextDefinition,
    GuiDrawingOrdinateDimension as DrawingOrdinateDimension,
    GuiDrawingOrdinateOrigin as DrawingOrdinateOrigin,
    GuiDrawingTextNoteDefinition as DrawingTextNoteDefinition,
};

/// Drawing general dimension, ordinate dimension, and local dimension-style mutations requested by the GUI.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiDrawingDimensionAction {
    Create {
        drawing: u64,
        dimension: Box<DrawingDimensionDefinition>,
    },
    CreateBatch {
        drawing: u64,
        dimensions: Vec<DrawingDimensionDefinition>,
    },
    Update {
        drawing: u64,
        dimension: Box<DrawingDimensionDefinition>,
    },
    UpdateBatch {
        drawing: u64,
        label: String,
        dimensions: Vec<DrawingDimensionDefinition>,
    },
    Delete {
        drawing: u64,
        name: String,
    },
    CreateOrdinateBatch {
        drawing: u64,
        origin: Box<DrawingOrdinateOrigin>,
        dimensions: Vec<DrawingOrdinateDimension>,
    },
    CreateOrdinateSet {
        drawing: u64,
        origin: Option<Box<DrawingOrdinateOrigin>>,
        dimensions: Vec<DrawingOrdinateDimension>,
    },
    CreateOrdinate {
        drawing: u64,
        dimension: Box<DrawingOrdinateDimension>,
    },
    UpdateOrdinate {
        drawing: u64,
        dimension: Box<DrawingOrdinateDimension>,
    },
    UpdateOrdinateBatch {
        drawing: u64,
        label: String,
        dimensions: Vec<DrawingOrdinateDimension>,
    },
    DeleteOrdinate {
        drawing: u64,
        name: String,
    },
    SetOrdinateOriginVisibility {
        drawing: u64,
        origin_name: String,
        visible: bool,
    },
    SaveStyle {
        drawing: u64,
        style: Box<DrawingDimensionStyle>,
    },
    CopyStyle {
        drawing: u64,
        source_name: String,
        new_name: String,
        add_to_standard: bool,
    },
    CreateLeaderText {
        drawing: u64,
        leader_text: Box<DrawingLeaderTextDefinition>,
    },
    UpdateLeaderText {
        drawing: u64,
        leader_text: Box<DrawingLeaderTextDefinition>,
    },
    DeleteLeaderText {
        drawing: u64,
        name: String,
    },
    CreateGeneralTable {
        drawing: u64,
        table: Box<DrawingGeneralTableDefinition>,
    },
    UpdateGeneralTable {
        drawing: u64,
        table: Box<DrawingGeneralTableDefinition>,
    },
    UpdateGeneralTablesFromCsv {
        drawing: u64,
        csv_path: String,
        content: String,
    },
    DeleteGeneralTable {
        drawing: u64,
        name: String,
    },
    CreateTextNote {
        drawing: u64,
        text_note: Box<DrawingTextNoteDefinition>,
    },
    UpdateTextNote {
        drawing: u64,
        text_note: Box<DrawingTextNoteDefinition>,
    },
    DeleteTextNote {
        drawing: u64,
        name: String,
    },
}
