// SPDX-License-Identifier: GPL-2.0-only
//! Interactive assembly component placement state, actions, and viewport menus.

pub(crate) mod context_menu;
pub(crate) mod occurrence_menu;

/// Live interactive component placement state owned by `DesktopOwner`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiAssemblyPlacementState {
    pub assembly: u64,
    pub name_stem: String,
    pub placed_count: usize,
    pub use_imates: bool,
    pub rotation_deg: [i32; 3],
}

/// GUI actions controlling interactive assembly component placement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiAssemblyPlacementAction {
    /// Start interactive placement (with live preview and repeat placement) for a file or open doc.
    Start {
        assembly: u64,
        path: Option<String>,
        source: Option<u64>,
        name_stem: String,
        associative: bool,
    },
    /// Rotate the pending placement preview by 90 degrees around X (0), Y (1), or Z (2).
    Rotate90 { axis: u8 },
    /// Toggle Use iMates during interactive placement.
    ToggleUseIMates,
    /// Place one occurrence grounded at the assembly origin.
    PlaceGroundedAtOrigin,
    /// End the active repeat placement command and return command status to Ready.
    End,
    /// Control interactive assembly Free Move.
    FreeMove(crate::GuiAssemblyFreeMoveAction),
}

impl GuiAssemblyPlacementAction {
    pub(crate) fn enabled(&self, state: &crate::GuiCommandState) -> bool {
        match self {
            Self::Start {
                assembly,
                path,
                source,
                name_stem,
                ..
            } => {
                state.document == Some(*assembly)
                    && !state.active_express()
                    && state.document_type == Some(oblikovati_api::types::DOCUMENT_ASSEMBLY)
                    && !state.transaction_open
                    && !name_stem.trim().is_empty()
                    && (path.as_deref().is_some_and(|p| !p.trim().is_empty()) || source.is_some())
            }
            Self::End => true,
            Self::Rotate90 { .. } | Self::ToggleUseIMates | Self::PlaceGroundedAtOrigin => {
                state.assembly_placement.is_some()
            }
            Self::FreeMove(action) => action.enabled(state),
        }
    }
}
