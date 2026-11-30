// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI action, request, pick, and preview types for Part Freeform Quadball (#3918).
use crate::{GuiAuthoringContext, GuiCommandState, GuiOriginPlaneKind};
use oblikovati_model::feature::{
    FeatureId, freeform::MIN_QUADBALL_FACES, work_plane::WorkPlaneReference,
};

/// Active picking target inside the Freeform Quadball dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformQuadballPickTarget {
    #[default]
    Plane,
    Center,
}

/// Live or committed Freeform Quadball request sent from the Quadball dialog to `DesktopOwner`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformQuadballRequest {
    pub document: u64,
    pub generation: u64,
    pub form_id: Option<FeatureId>,
    pub plane: WorkPlaneReference,
    pub center_cm: [f64; 2],
    pub radius_cm: f64,
    pub faces: u32,
    pub symmetry_x: bool,
    pub symmetry_y: bool,
    pub symmetry_z: bool,
}

/// Preview status published by `DesktopOwner` for the active Freeform Quadball draft.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformQuadballPreview {
    Ready,
    Incomplete,
    Failed(String),
}

/// Generation-scoped preview snapshot consumed by `FreeformQuadballDialog`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformQuadballPreviewState {
    pub request: GuiFreeformQuadballRequest,
    pub result: GuiFreeformQuadballPreview,
}

/// Plane or center pick delivered from `DesktopOwner` to `FreeformQuadballDialog`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformQuadballPick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub plane: Option<(WorkPlaneReference, String)>,
    pub center_cm: Option<[f64; 2]>,
}

/// Typed GUI actions for the Freeform Quadball command.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformQuadballAction {
    Open,
    SetPickTarget(GuiFreeformQuadballPickTarget),
    PickOriginPlane(GuiOriginPlaneKind),
    Preview(Box<GuiFreeformQuadballRequest>),
    Commit(Box<GuiFreeformQuadballRequest>),
    Clear,
}

impl GuiFreeformQuadballAction {
    /// Whether this Freeform Quadball action is enabled in the current authoring context.
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        let ready = state.document.is_some()
            && !state.transaction_open
            && matches!(
                state.authoring,
                GuiAuthoringContext::Part | GuiAuthoringContext::Freeform
            )
            && state.certified_part_feature_available;
        match self {
            Self::Open | Self::SetPickTarget(_) | Self::PickOriginPlane(_) => ready,
            Self::Clear => true,
            Self::Preview(req) => {
                ready
                    && state.document == Some(req.document)
                    && state.document_generation == Some(req.generation)
                    && req.radius_cm.is_finite()
                    && req.radius_cm > 0.0
                    && req.faces >= MIN_QUADBALL_FACES
            }
            Self::Commit(req) => {
                ready
                    && state.document == Some(req.document)
                    && state.document_generation == Some(req.generation)
                    && state
                        .freeform_quadball_preview
                        .as_ref()
                        .is_some_and(|preview| {
                            preview.request == **req
                                && matches!(preview.result, GuiFreeformQuadballPreview::Ready)
                        })
            }
        }
    }
}
