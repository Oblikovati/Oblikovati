// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI action, option, pick, request, and preview types for Freeform Insert Edge (#3918).
use crate::{GuiAuthoringContext, GuiCommandState};

/// Side option for inserting an offset edge loop relative to the selected edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformInsertEdgeSide {
    #[default]
    Single,
    Both,
}

impl GuiFreeformInsertEdgeSide {
    /// All supported side options in display order.
    pub const ALL: [Self; 2] = [Self::Single, Self::Both];

    /// Display label shown in the Insert Edge dialog.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Single => "Single",
            Self::Both => "Both",
        }
    }
}

/// Insertion mode for Freeform Insert Edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformInsertEdgeMode {
    #[default]
    Simple,
    Exact,
}

impl GuiFreeformInsertEdgeMode {
    /// All supported insertion modes in display order.
    pub const ALL: [Self; 2] = [Self::Simple, Self::Exact];

    /// Display label shown in the Insert Edge dialog.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Simple => "Simple",
            Self::Exact => "Exact",
        }
    }
}

/// Selected freeform control-cage edge identified in world coordinates (cm).
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformInsertEdgeSelection {
    pub edge_index: usize,
    pub a_world_cm: [f64; 3],
    pub b_world_cm: [f64; 3],
    pub label: String,
}

/// Live or committed Freeform Insert Edge request sent to `DesktopOwner`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformInsertEdgeRequest {
    pub document: u64,
    pub generation: u64,
    pub edge: GuiFreeformInsertEdgeSelection,
    pub location: f64,
    pub side: GuiFreeformInsertEdgeSide,
    pub mode: GuiFreeformInsertEdgeMode,
}

/// Preview status published by `DesktopOwner` for the active Freeform Insert Edge draft.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformInsertEdgePreview {
    Ready {
        segment_count: usize,
        centroid_cm: [f64; 3],
    },
    Incomplete,
    Failed(String),
}

/// Generation-scoped preview snapshot consumed by `FreeformInsertEdgeDialog`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformInsertEdgePreviewState {
    pub request: GuiFreeformInsertEdgeRequest,
    pub result: GuiFreeformInsertEdgePreview,
}

/// Edge pick delivered from `DesktopOwner` to `FreeformInsertEdgeDialog`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformInsertEdgePick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub edge: GuiFreeformInsertEdgeSelection,
}

/// Typed GUI actions for the Freeform Insert Edge command.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformInsertEdgeAction {
    Open,
    Preview(Box<GuiFreeformInsertEdgeRequest>),
    Commit(Box<GuiFreeformInsertEdgeRequest>),
    Clear,
}

impl GuiFreeformInsertEdgeAction {
    /// Whether this Freeform Insert Edge action is enabled in the current authoring context.
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        let ready = state.document.is_some()
            && !state.transaction_open
            && state.authoring == GuiAuthoringContext::Freeform
            && state.active_freeform_feature.is_some()
            && state.certified_part_feature_available;
        match self {
            Self::Open => ready,
            Self::Clear => true,
            Self::Preview(req) => {
                ready
                    && state.document == Some(req.document)
                    && state.document_generation == Some(req.generation)
                    && req.location.is_finite()
                    && req.location > 0.0
                    && req.location < 1.0
            }
            Self::Commit(req) => {
                ready
                    && state.document == Some(req.document)
                    && state.document_generation == Some(req.generation)
                    && state
                        .freeform_insert_edge_preview
                        .as_ref()
                        .is_some_and(|preview| {
                            preview.request == **req
                                && matches!(
                                    preview.result,
                                    GuiFreeformInsertEdgePreview::Ready { .. }
                                )
                        })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_model::feature::FeatureId;

    fn freeform_state() -> GuiCommandState {
        GuiCommandState {
            document: Some(1),
            document_generation: Some(2),
            authoring: GuiAuthoringContext::Freeform,
            active_freeform_feature: Some(FeatureId(1)),
            certified_part_feature_available: true,
            ..GuiCommandState::default()
        }
    }

    fn sample_request(location: f64) -> GuiFreeformInsertEdgeRequest {
        GuiFreeformInsertEdgeRequest {
            document: 1,
            generation: 2,
            edge: GuiFreeformInsertEdgeSelection {
                edge_index: 0,
                a_world_cm: [3.75, -2.5, 0.0],
                b_world_cm: [3.75, -2.5, 1.25],
                label: "Vertical Edge".into(),
            },
            location,
            side: GuiFreeformInsertEdgeSide::Single,
            mode: GuiFreeformInsertEdgeMode::Simple,
        }
    }

    #[test]
    fn open_and_preview_enablement_validate_context_and_location() {
        let mut state = freeform_state();
        assert!(GuiFreeformInsertEdgeAction::Open.enabled(&state));
        assert!(
            GuiFreeformInsertEdgeAction::Preview(Box::new(sample_request(0.5))).enabled(&state)
        );
        assert!(
            !GuiFreeformInsertEdgeAction::Preview(Box::new(sample_request(0.0))).enabled(&state)
        );
        assert!(
            !GuiFreeformInsertEdgeAction::Preview(Box::new(sample_request(1.0))).enabled(&state)
        );
        state.authoring = GuiAuthoringContext::Part;
        assert!(!GuiFreeformInsertEdgeAction::Open.enabled(&state));
    }

    #[test]
    fn commit_requires_matching_ready_preview() {
        let req = sample_request(0.3);
        let mut state = freeform_state();
        assert!(!GuiFreeformInsertEdgeAction::Commit(Box::new(req.clone())).enabled(&state));
        state.freeform_insert_edge_preview = Some(GuiFreeformInsertEdgePreviewState {
            request: req.clone(),
            result: GuiFreeformInsertEdgePreview::Ready {
                segment_count: 8,
                centroid_cm: [1.0, 0.0, 1.25],
            },
        });
        assert!(GuiFreeformInsertEdgeAction::Commit(Box::new(req)).enabled(&state));
    }
}
