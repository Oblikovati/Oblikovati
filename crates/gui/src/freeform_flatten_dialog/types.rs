// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI action, mode, pick-target, and state types for Freeform Flatten (#3918).
use crate::{GuiAuthoringContext, GuiCommandState, GuiOriginPlaneKind};
use oblikovati_model::feature::work_plane::WorkPlaneReference;

/// Minimum number of selected control-cage vertices required by Flatten.
pub const MIN_FLATTEN_VERTICES: usize = 4;

/// Target plane mode inside the Freeform Flatten dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformFlattenMode {
    #[default]
    AutoFit,
    ParallelPlane,
}

impl GuiFreeformFlattenMode {
    /// Human-readable label for the mode button; example: `GuiFreeformFlattenMode::AutoFit.label()`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::AutoFit => "Auto Fit",
            Self::ParallelPlane => "Parallel Plane",
        }
    }
}

/// Active viewport/browser picking target inside the Freeform Flatten dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformFlattenPickTarget {
    #[default]
    Vertices,
    Plane,
}

/// Snapshot of the active Freeform Flatten draft published by `DesktopOwner`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiFreeformFlattenState {
    pub document: u64,
    pub generation: u64,
    pub active: bool,
    pub mode: GuiFreeformFlattenMode,
    pub pick_target: GuiFreeformFlattenPickTarget,
    pub selected_vertices: Vec<usize>,
    pub plane: Option<(WorkPlaneReference, String)>,
    pub preview_ready: bool,
}

impl GuiFreeformFlattenState {
    /// Status bar prompt reflecting the current Flatten requirement;
    /// example: `state.status_prompt()`.
    pub fn status_prompt(&self) -> &'static str {
        if self.selected_vertices.len() < MIN_FLATTEN_VERTICES {
            "Select at least four vertices to flatten"
        } else if self.mode == GuiFreeformFlattenMode::ParallelPlane && self.plane.is_none() {
            "Select a plane parallel to the flatten plane"
        } else {
            "Click OK to flatten the selected vertices"
        }
    }
}

/// Typed GUI actions for the Freeform Flatten command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiFreeformFlattenAction {
    Open,
    SetMode(GuiFreeformFlattenMode),
    SetPickTarget(GuiFreeformFlattenPickTarget),
    PickOriginPlane(GuiOriginPlaneKind),
    Commit,
    Clear,
}

impl GuiFreeformFlattenAction {
    /// Whether this Freeform Flatten action is enabled in the current authoring context.
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        let ready = state.document.is_some()
            && !state.transaction_open
            && state.authoring == GuiAuthoringContext::Freeform
            && state.certified_part_feature_available;
        match self {
            Self::Open | Self::SetMode(_) | Self::SetPickTarget(_) | Self::PickOriginPlane(_) => {
                ready
            }
            Self::Clear => true,
            Self::Commit => {
                ready
                    && state
                        .freeform_flatten
                        .as_ref()
                        .is_some_and(|flatten| flatten.active && flatten.preview_ready)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn freeform_state() -> GuiCommandState {
        GuiCommandState {
            document: Some(1),
            document_generation: Some(1),
            authoring: GuiAuthoringContext::Freeform,
            certified_part_feature_available: true,
            ..Default::default()
        }
    }

    #[test]
    fn enablement_requires_freeform_context_and_preview_ready_for_commit() {
        let mut state = freeform_state();
        assert!(GuiFreeformFlattenAction::Open.enabled(&state));
        assert!(!GuiFreeformFlattenAction::Commit.enabled(&state));

        state.freeform_flatten = Some(GuiFreeformFlattenState {
            document: 1,
            generation: 1,
            active: true,
            mode: GuiFreeformFlattenMode::AutoFit,
            pick_target: GuiFreeformFlattenPickTarget::Vertices,
            selected_vertices: vec![0, 1, 2],
            plane: None,
            preview_ready: false,
        });
        assert!(!GuiFreeformFlattenAction::Commit.enabled(&state));

        if let Some(flatten) = state.freeform_flatten.as_mut() {
            flatten.selected_vertices.push(3);
            flatten.preview_ready = true;
        }
        assert!(GuiFreeformFlattenAction::Commit.enabled(&state));

        state.authoring = GuiAuthoringContext::Part;
        assert!(!GuiFreeformFlattenAction::Open.enabled(&state));
        assert!(!GuiFreeformFlattenAction::Commit.enabled(&state));
        assert!(GuiFreeformFlattenAction::Clear.enabled(&state));
    }
}
