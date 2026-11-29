// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI action, request, pick, and preview types for Freeform Mirror (#3918).
use crate::{GuiAuthoringContext, GuiCommandState, GuiOriginPlaneKind};
use oblikovati_model::feature::work_plane::WorkPlaneReference;

/// Active selection slot inside the Freeform Mirror dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformMirrorTarget {
    #[default]
    Body,
    MirrorPlane,
}

/// Live or committed Freeform Mirror request sent from the dialog to `DesktopOwner`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformMirrorRequest {
    pub document: u64,
    pub generation: u64,
    pub body_index: usize,
    pub plane: WorkPlaneReference,
    pub weld: bool,
    pub weld_tolerance_mm: f64,
}

/// Preview status published by `DesktopOwner` for the active Freeform Mirror draft.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformMirrorPreview {
    Ready { mirrored_triangles: usize },
    Failed(String),
}

/// Generation-scoped preview snapshot consumed by `FreeformMirrorDialog`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformMirrorPreviewState {
    pub request: GuiFreeformMirrorRequest,
    pub result: GuiFreeformMirrorPreview,
}

/// Body or mirror-plane pick delivered from `DesktopOwner` to `FreeformMirrorDialog`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformMirrorPick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub body_index: Option<usize>,
    pub plane: Option<(WorkPlaneReference, String)>,
}

/// Typed GUI actions for the Freeform Mirror command.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformMirrorAction {
    Open,
    SetPickTarget(GuiFreeformMirrorTarget),
    PickOriginPlane(GuiOriginPlaneKind),
    Preview(Box<GuiFreeformMirrorRequest>),
    Commit(Box<GuiFreeformMirrorRequest>),
    Clear,
}

impl GuiFreeformMirrorAction {
    /// Whether this Freeform Mirror action is enabled in the current authoring context.
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        let ready = state.document.is_some()
            && !state.transaction_open
            && state.authoring == GuiAuthoringContext::Freeform
            && state.certified_part_feature_available;
        match self {
            Self::Open | Self::SetPickTarget(_) | Self::PickOriginPlane(_) => ready,
            Self::Clear => true,
            Self::Preview(req) => {
                ready
                    && state.document == Some(req.document)
                    && state.document_generation == Some(req.generation)
                    && (!req.weld
                        || (req.weld_tolerance_mm.is_finite() && req.weld_tolerance_mm >= 0.0))
            }
            Self::Commit(req) => {
                ready
                    && state.document == Some(req.document)
                    && state.document_generation == Some(req.generation)
                    && state
                        .freeform_mirror_preview
                        .as_ref()
                        .is_some_and(|preview| {
                            preview.request == **req
                                && matches!(preview.result, GuiFreeformMirrorPreview::Ready { .. })
                        })
            }
        }
    }
}
