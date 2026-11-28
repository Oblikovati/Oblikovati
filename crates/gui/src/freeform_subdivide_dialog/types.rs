// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI action, request, pick, and preview types for Freeform Subdivide (#3918).
use crate::{GuiAuthoringContext, GuiCommandState};

/// Maximum subdivision count per axis in the Freeform Subdivide dialog.
pub const MAX_SUBDIVIDE_COUNT: u32 = 16;

/// Subdivision interpolation mode inside the Freeform Subdivide dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformSubdivideMode {
    #[default]
    Simple,
    Exact,
}

impl GuiFreeformSubdivideMode {
    /// Human-readable label for the mode toggle; example: `GuiFreeformSubdivideMode::Simple.label()`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Simple => "Simple",
            Self::Exact => "Exact",
        }
    }
}

/// Live preview or committed request sent from `FreeformSubdivideDialog` to `DesktopOwner`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiFreeformSubdivideRequest {
    pub document: u64,
    pub generation: u64,
    pub faces: Vec<usize>,
    pub width: u32,
    pub length: u32,
    pub mode: GuiFreeformSubdivideMode,
}

/// Preview status published by `DesktopOwner` for the active Freeform Subdivide draft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiFreeformSubdividePreview {
    Ready,
    Failed(String),
}

/// Generation-scoped preview snapshot consumed by `FreeformSubdivideDialog`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiFreeformSubdividePreviewState {
    pub request: GuiFreeformSubdivideRequest,
    pub result: GuiFreeformSubdividePreview,
}

/// Freeform face pick delivered from `DesktopOwner` to `FreeformSubdivideDialog`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiFreeformSubdividePick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub face_index: usize,
}

/// Typed GUI actions for the Freeform Subdivide command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiFreeformSubdivideAction {
    Open,
    Preview(GuiFreeformSubdivideRequest),
    Commit(GuiFreeformSubdivideRequest),
    Clear,
}

impl GuiFreeformSubdivideAction {
    /// Whether this Freeform Subdivide action is enabled in the current authoring context.
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        let ready = state.document.is_some()
            && !state.transaction_open
            && state.authoring == GuiAuthoringContext::Freeform
            && state.certified_part_feature_available;
        match self {
            Self::Open => ready,
            Self::Clear => true,
            Self::Preview(req) => {
                ready
                    && state.document == Some(req.document)
                    && state.document_generation == Some(req.generation)
                    && !req.faces.is_empty()
                    && (1..=MAX_SUBDIVIDE_COUNT).contains(&req.width)
                    && (1..=MAX_SUBDIVIDE_COUNT).contains(&req.length)
            }
            Self::Commit(req) => {
                ready
                    && state.document == Some(req.document)
                    && state.document_generation == Some(req.generation)
                    && state.freeform_subdivide_preview.as_ref().is_some_and(|p| {
                        p.request == *req && matches!(p.result, GuiFreeformSubdividePreview::Ready)
                    })
            }
        }
    }
}
