// SPDX-License-Identifier: GPL-2.0-only
//! GUI shell actions for creating, editing, deleting, and styling drawing general dimensions.
use oblikovati_model::drawing::{DrawingDimensionDefinition, DrawingDimensionStyle};

/// Drawing general dimension and local dimension-style mutations requested by the GUI.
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
}
