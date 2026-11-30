// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI state, mode, selector, and action types for Freeform Align Form (#3918).
use crate::{GuiAuthoringContext, GuiCommandState, GuiOriginPlaneKind};

/// Alignment source mode inside the Freeform Align Form task dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformAlignMode {
    #[default]
    Vertex,
    SymmetryPlane,
}

impl GuiFreeformAlignMode {
    /// Human-readable label shown on the mode toggle button.
    pub fn label(self) -> &'static str {
        match self {
            Self::Vertex => "Vertex",
            Self::SymmetryPlane => "Symmetry Plane",
        }
    }
}

/// Active selection collector inside the Freeform Align Form task dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformAlignSelector {
    #[default]
    Geometry,
    TargetPlane,
}

impl GuiFreeformAlignSelector {
    /// Status-bar prompt while picking geometry or a target plane.
    pub fn status_prompt(self, mode: GuiFreeformAlignMode) -> &'static str {
        match (self, mode) {
            (Self::Geometry, GuiFreeformAlignMode::Vertex) => "Select a freeform vertex to align",
            (Self::Geometry, GuiFreeformAlignMode::SymmetryPlane) => {
                "Select a displayed symmetry plane to align"
            }
            (Self::TargetPlane, _) => "Select a work plane or planar face as the target plane",
        }
    }
}

/// Live Freeform Align Form selection, preview, and committed-alignment summary from `DesktopOwner`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiFreeformAlignState {
    pub active: bool,
    pub mode: GuiFreeformAlignMode,
    pub active_selector: GuiFreeformAlignSelector,
    pub geometry_selected: bool,
    pub geometry_label: Option<String>,
    pub target_plane_label: Option<String>,
    pub flip: bool,
    pub preview_valid: bool,
    pub committed_alignment_count: usize,
}

/// Typed GUI actions for the Freeform Align Form command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiFreeformAlignAction {
    Begin,
    SetMode(GuiFreeformAlignMode),
    SetActiveSelector(GuiFreeformAlignSelector),
    PickOriginPlane(GuiOriginPlaneKind),
    ToggleFlip,
    Commit,
    Cancel,
}

impl GuiFreeformAlignAction {
    /// Whether this Freeform Align Form action is enabled in the current authoring context.
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        let doc_ready = state.document.is_some()
            && !state.transaction_open
            && state.certified_part_feature_available
            && state.authoring == GuiAuthoringContext::Freeform;
        match self {
            Self::Begin
            | Self::SetMode(_)
            | Self::SetActiveSelector(_)
            | Self::PickOriginPlane(_)
            | Self::ToggleFlip => doc_ready,
            Self::Commit => {
                doc_ready
                    && state
                        .freeform_align
                        .as_ref()
                        .is_some_and(|a| a.active && a.preview_valid)
            }
            Self::Cancel => true,
        }
    }
}
