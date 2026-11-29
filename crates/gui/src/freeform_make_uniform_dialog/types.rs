// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI state and action types for Freeform Make Uniform (#3918).
use crate::{GuiAuthoringContext, GuiCommandState};

/// Live Freeform Make Uniform selection and mesh-revision state from `DesktopOwner`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiFreeformMakeUniformState {
    pub active: bool,
    pub selected_body_count: usize,
    pub mesh_revision: u64,
}

/// Typed GUI actions for the Freeform Make Uniform command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiFreeformMakeUniformAction {
    Begin,
    Commit,
    Cancel,
}

impl GuiFreeformMakeUniformAction {
    /// Whether this Freeform Make Uniform action is enabled in the current authoring context.
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        let doc_ready = state.document.is_some()
            && !state.transaction_open
            && state.certified_part_feature_available
            && state.authoring == GuiAuthoringContext::Freeform;
        match self {
            Self::Begin => doc_ready,
            Self::Commit => {
                doc_ready
                    && state
                        .freeform_make_uniform
                        .as_ref()
                        .is_some_and(|m| m.active && m.selected_body_count > 0)
            }
            Self::Cancel => true,
        }
    }
}
