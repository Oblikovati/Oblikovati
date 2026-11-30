// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI action and selection-mode types for Part Freeform Face (#3918).
use crate::{GuiAuthoringContext, GuiCommandState};

/// Creation mode inside the Freeform Face dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformFaceMode {
    #[default]
    Simple,
    Edge,
}

impl GuiFreeformFaceMode {
    /// Human-readable label for the mode toggle; example: `GuiFreeformFaceMode::Simple.label()`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Simple => "Simple",
            Self::Edge => "Edge",
        }
    }

    /// Status-bar prompt displayed while this mode is active.
    pub const fn status_prompt(self) -> &'static str {
        match self {
            Self::Simple => "Select face corners on a plane or existing vertices",
            Self::Edge => "Select an edge and the last face corners",
        }
    }
}

/// Side-count choice inside the Freeform Face dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformFaceSides {
    #[default]
    Four,
    Multiple,
}

impl GuiFreeformFaceSides {
    /// Human-readable label for the sides toggle; example: `GuiFreeformFaceSides::Four.label()`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Four => "Four",
            Self::Multiple => "Multiple",
        }
    }
}

/// Typed GUI actions for the Freeform Face command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiFreeformFaceAction {
    Open,
    Clear,
}

impl GuiFreeformFaceAction {
    /// Whether this Freeform Face action is enabled in the current authoring context.
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        match self {
            Self::Open => {
                state.document.is_some()
                    && !state.transaction_open
                    && matches!(
                        state.authoring,
                        GuiAuthoringContext::Part | GuiAuthoringContext::Freeform
                    )
                    && state.certified_part_feature_available
            }
            Self::Clear => true,
        }
    }
}
