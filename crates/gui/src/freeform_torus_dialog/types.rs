// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI action, request, pick, and preview types for Part Freeform Torus (#3918).
use crate::{GuiAuthoringContext, GuiCommandState, GuiFreeformBoxPickTarget, GuiOriginPlaneKind};
use oblikovati_model::feature::{
    FeatureId,
    freeform::{MAX_TORUS_FACES, MIN_TORUS_FACES},
    work_plane::WorkPlaneReference,
};

/// Live or committed Freeform Torus request sent from the Torus dialog to `DesktopOwner`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformTorusRequest {
    pub document: u64,
    pub generation: u64,
    pub form_id: Option<FeatureId>,
    pub plane: WorkPlaneReference,
    pub center_cm: [f64; 2],
    pub radius_cm: f64,
    pub ring_cm: f64,
    pub radius_faces: u32,
    pub ring_faces: u32,
    pub symmetry_x: bool,
    pub symmetry_y: bool,
    pub symmetry_z: bool,
}

/// Preview status published by `DesktopOwner` for the active Freeform Torus draft.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformTorusPreview {
    Ready,
    Incomplete,
    Failed(String),
}

/// Generation-scoped preview snapshot consumed by `FreeformTorusDialog`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformTorusPreviewState {
    pub request: GuiFreeformTorusRequest,
    pub result: GuiFreeformTorusPreview,
}

/// Plane or center pick delivered from `DesktopOwner` to `FreeformTorusDialog`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformTorusPick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub plane: Option<(WorkPlaneReference, String)>,
    pub center_cm: Option<[f64; 2]>,
}

/// Typed GUI actions for the Freeform Torus command.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformTorusAction {
    Open,
    SetPickTarget(GuiFreeformBoxPickTarget),
    PickOriginPlane(GuiOriginPlaneKind),
    Preview(Box<GuiFreeformTorusRequest>),
    Commit(Box<GuiFreeformTorusRequest>),
    Clear,
}

impl GuiFreeformTorusAction {
    /// Whether this Freeform Torus action is enabled in the current authoring context.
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
                    && req.ring_cm.is_finite()
                    && req.ring_cm > 1.0e-5
                    && req.radius_cm > req.ring_cm + 1.0e-5
                    && (MIN_TORUS_FACES..=MAX_TORUS_FACES).contains(&req.radius_faces)
                    && (MIN_TORUS_FACES..=MAX_TORUS_FACES).contains(&req.ring_faces)
            }
            Self::Commit(req) => {
                ready
                    && state.document == Some(req.document)
                    && state.document_generation == Some(req.generation)
                    && state
                        .freeform_torus_preview
                        .as_ref()
                        .is_some_and(|preview| {
                            preview.request == **req
                                && matches!(preview.result, GuiFreeformTorusPreview::Ready)
                        })
            }
        }
    }
}
