// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI types and actions for Freeform Match Edge (#3918).
use crate::{GuiAuthoringContext, GuiCommandState};

/// Active edge picking target inside the Freeform Match Edge dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformMatchEdgePickTarget {
    #[default]
    FreeformEdge,
    TargetEdge,
}

/// Continuity condition for Freeform Match Edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformMatchEdgeContinuity {
    Position,
    #[default]
    Tangent,
    Curvature,
}

impl GuiFreeformMatchEdgeContinuity {
    /// Human-readable label shown in the Match Edge dialog.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Position => "Position",
            Self::Tangent => "Tangent",
            Self::Curvature => "Curvature",
        }
    }
}

/// Live snapshot of Freeform Match Edge state published by `DesktopOwner`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformMatchEdgeState {
    pub active: bool,
    pub pick_target: GuiFreeformMatchEdgePickTarget,
    pub freeform_edge_count: usize,
    pub target_edge_count: usize,
    pub continuity: GuiFreeformMatchEdgeContinuity,
    pub tangent_scale: f64,
    pub requested_tolerance_mm: f64,
    pub achieved_tolerance_mm: Option<f64>,
    pub target_chain: bool,
    pub flipped: bool,
    pub preview_active: bool,
    pub commit_error: Option<String>,
}

impl Default for GuiFreeformMatchEdgeState {
    fn default() -> Self {
        Self {
            active: false,
            pick_target: GuiFreeformMatchEdgePickTarget::FreeformEdge,
            freeform_edge_count: 0,
            target_edge_count: 0,
            continuity: GuiFreeformMatchEdgeContinuity::Tangent,
            tangent_scale: 1.0,
            requested_tolerance_mm: 0.001,
            achieved_tolerance_mm: None,
            target_chain: false,
            flipped: false,
            preview_active: false,
            commit_error: None,
        }
    }
}

/// Typed GUI actions for Freeform Match Edge.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformMatchEdgeAction {
    Open,
    Begin,
    SetPickTarget(GuiFreeformMatchEdgePickTarget),
    SetContinuity(GuiFreeformMatchEdgeContinuity),
    SetTangentScale(f64),
    SetRequestedTolerance(f64),
    SetTargetChain(bool),
    ToggleFlip,
    ClearEdges,
    ClearTarget,
    Commit,
    DismissFailure,
    Cancel,
}

impl GuiFreeformMatchEdgeAction {
    /// Whether this Match Edge action is enabled in the current authoring context.
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        let ready = state.document.is_some()
            && !state.transaction_open
            && state.authoring == GuiAuthoringContext::Freeform
            && state.certified_part_feature_available;
        match self {
            Self::Cancel | Self::DismissFailure => true,
            Self::Commit => {
                ready
                    && state.freeform_match_edge.as_ref().is_some_and(|m| {
                        m.active && m.freeform_edge_count > 0 && m.target_edge_count > 0
                    })
            }
            _ => ready,
        }
    }
}
