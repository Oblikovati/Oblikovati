// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI action, request, pick, and preview types for Part Freeform Thicken (#3918).
use crate::{GuiAuthoringContext, GuiCommandState};
use oblikovati_model::feature::{
    FeatureId,
    freeform::{FreeformThickenDirection, FreeformThickenType},
    work_axis::WorkAxisReference,
};

/// Active picking target inside the Freeform Thicken dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformThickenPickTarget {
    #[default]
    Body,
    Axis,
}

/// Direction mode radio state in the Freeform Thicken dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformThickenDirectionMode {
    #[default]
    Normal,
    Axis,
}

/// Live or committed Freeform Thicken request sent from the dialog to `DesktopOwner`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformThickenRequest {
    pub document: u64,
    pub generation: u64,
    pub form_id: FeatureId,
    pub body_index: usize,
    pub thicken_type: FreeformThickenType,
    pub thickness_cm: f64,
    pub direction: FreeformThickenDirection,
    pub reverse: bool,
}

/// Preview status published by `DesktopOwner` for the active Freeform Thicken draft.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformThickenPreview {
    Ready,
    Incomplete,
    Failed(String),
}

/// Generation-scoped preview snapshot consumed by `FreeformThickenDialog`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformThickenPreviewState {
    pub request: GuiFreeformThickenRequest,
    pub result: GuiFreeformThickenPreview,
}

/// Body or axis pick delivered from `DesktopOwner` to `FreeformThickenDialog`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformThickenPick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub body: Option<(usize, String)>,
    pub axis: Option<(WorkAxisReference, String)>,
}

/// Typed GUI actions for the Freeform Thicken command.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformThickenAction {
    Open,
    SetPickTarget(GuiFreeformThickenPickTarget),
    PickOriginAxis(WorkAxisReference),
    Preview(Box<GuiFreeformThickenRequest>),
    ClearPreview,
    Commit(Box<GuiFreeformThickenRequest>),
    Clear,
}

impl GuiFreeformThickenAction {
    /// Whether this Freeform Thicken action is enabled in the current authoring context.
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        let ready = state.document.is_some()
            && !state.transaction_open
            && state.authoring == GuiAuthoringContext::Freeform
            && state.active_freeform_feature.is_some()
            && state.certified_part_feature_available;
        match self {
            Self::Open | Self::SetPickTarget(_) | Self::PickOriginAxis(_) => ready,
            Self::Clear | Self::ClearPreview => true,
            Self::Preview(req) => {
                ready
                    && state.document == Some(req.document)
                    && state.document_generation == Some(req.generation)
                    && state.active_freeform_feature == Some(req.form_id)
                    && req.thickness_cm.is_finite()
                    && req.thickness_cm > 1.0e-5
            }
            Self::Commit(req) => {
                ready
                    && state.document == Some(req.document)
                    && state.document_generation == Some(req.generation)
                    && state.active_freeform_feature == Some(req.form_id)
                    && state
                        .freeform_thicken_preview
                        .as_ref()
                        .is_some_and(|preview| {
                            preview.request == **req
                                && matches!(preview.result, GuiFreeformThickenPreview::Ready)
                        })
            }
        }
    }
}
