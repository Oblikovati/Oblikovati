// SPDX-License-Identifier: GPL-2.0-only
//! Shared GUI state and actions for 2D sketch block creation, editing, and definition properties.
use crate::GuiSketchTool;
use oblikovati_model::sketch::SketchEntityId;

/// Block-specific GUI actions dispatched to the document owner.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiSketchBlockAction {
    /// Switch between geometry accumulation and insertion-point picking.
    SetPickMode { insertion_point: bool },
    /// Create a block from selected entities with metadata.
    Create {
        name: String,
        description: String,
        insertion_point_visible: bool,
    },
    /// Dismiss the duplicate-name failure window and reset the Create Block selection.
    ResetCreateFailure,
    /// Enter Edit Block on a definition (optionally through a specific placed instance).
    EditBlock {
        definition: String,
        instance: Option<SketchEntityId>,
    },
    /// Set or clear a block definition's presentation color override.
    SetDefinitionColor {
        name: String,
        color: Option<[u8; 3]>,
    },
}

/// Summary of one block definition's presentation properties for Geometry Properties.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiBlockDefinitionProperties {
    pub name: String,
    pub color: Option<[u8; 3]>,
    pub mixed_color: bool,
    pub scale: Option<f32>,
}

/// Live block authoring state projected from the desktop owner into the GUI.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiSketchBlockState {
    pub insertion_point_pick_active: bool,
    pub insertion_point: Option<[f64; 2]>,
    pub create_failure: Option<String>,
    pub editing_block: Option<String>,
    pub last_circle_tool: Option<GuiSketchTool>,
    pub definition_properties: Vec<GuiBlockDefinitionProperties>,
}
