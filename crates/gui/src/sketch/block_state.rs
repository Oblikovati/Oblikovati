// SPDX-License-Identifier: GPL-2.0-only
//! Shared GUI state and actions for 2D sketch block creation, placement, editing, and properties.
use crate::{GuiCommandState, GuiSketchTool};
use oblikovati_foundation::SketchLocalEntityId as SketchEntityId;

/// Block-specific GUI actions dispatched to the document owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiSketchBlockAction {
    /// Open a block definition in its own definition-editing sketch.
    EditDefinition(String),
    /// Toggle autoproject during active Place Block placement.
    ToggleAutoproject,
    /// Cancel active Place Block placement.
    CancelPlacement,
    /// Switch between geometry accumulation and insertion-point picking in Create Block.
    SetPickMode { insertion_point: bool },
    /// Create a block from selected entities with metadata.
    Create {
        name: String,
        description: String,
        insertion_point_visible: bool,
    },
    /// Dismiss the duplicate-name failure window and reset the Create Block selection.
    ResetCreateFailure,
    /// Enter in-place Edit Block on a placed block instance within the active sketch.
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

impl GuiSketchBlockAction {
    /// Whether this block action can run in the current GUI state.
    pub fn enabled(&self, state: &GuiCommandState) -> bool {
        match self {
            Self::EditDefinition(name) => {
                !state.transaction_open && state.sketch_block_names.contains(name)
            }
            Self::ToggleAutoproject | Self::CancelPlacement => {
                state.sketch_block_placement.is_some()
            }
            Self::SetPickMode { .. } => state.sketch_at_ready && !state.transaction_open,
            Self::Create { name, .. } => {
                state.sketch_at_ready
                    && !state.transaction_open
                    && !name.contains('\0')
                    && !state.sketch_selection.entities.is_empty()
            }
            Self::ResetCreateFailure => true,
            Self::EditBlock { definition, .. } => {
                state.sketch_at_ready
                    && !state.transaction_open
                    && state.sketch_block.editing_block.is_none()
                    && state
                        .sketch_block_names
                        .iter()
                        .any(|item| item == definition)
            }
            Self::SetDefinitionColor { name, .. } => {
                state.document.is_some()
                    && !state.transaction_open
                    && state.sketch_block_names.iter().any(|item| item == name)
            }
        }
    }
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
