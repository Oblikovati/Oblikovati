// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI action, request, pick, and preview types for Part Freeform Sphere (#3918).
use crate::{GuiAuthoringContext, GuiCommandState, GuiOriginPlaneKind};
use oblikovati_model::feature::{FeatureId, work_plane::WorkPlaneReference};

/// Active picking target inside the Freeform Sphere dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformSpherePickTarget {
    #[default]
    Plane,
    Center,
}

/// Live or committed Freeform Sphere request sent from the Sphere dialog to `DesktopOwner`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformSphereRequest {
    pub document: u64,
    pub generation: u64,
    pub form_id: Option<FeatureId>,
    pub plane: WorkPlaneReference,
    pub center_cm: [f64; 2],
    pub radius_cm: f64,
    pub longitude: u32,
    pub latitude: u32,
    pub symmetry_x: bool,
    pub symmetry_y: bool,
    pub symmetry_z: bool,
}

/// Preview status published by `DesktopOwner` for the active Freeform Sphere draft.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformSpherePreview {
    Ready,
    Incomplete,
    Failed(String),
}

/// Generation-scoped preview snapshot consumed by `FreeformSphereDialog`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformSpherePreviewState {
    pub request: GuiFreeformSphereRequest,
    pub result: GuiFreeformSpherePreview,
}

/// Plane or center pick delivered from `DesktopOwner` to `FreeformSphereDialog`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformSpherePick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub plane: Option<(WorkPlaneReference, String)>,
    pub center_cm: Option<[f64; 2]>,
}

/// Typed GUI actions for the Freeform Sphere command.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformSphereAction {
    Open,
    SetPickTarget(GuiFreeformSpherePickTarget),
    PickOriginPlane(GuiOriginPlaneKind),
    Preview(Box<GuiFreeformSphereRequest>),
    Commit(Box<GuiFreeformSphereRequest>),
    Clear,
}

impl GuiFreeformSphereAction {
    /// Whether this Freeform Sphere action is enabled in the current authoring context.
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
                    && req.longitude >= 1
                    && req.latitude >= 1
            }
            Self::Commit(req) => {
                ready
                    && state.document == Some(req.document)
                    && state.document_generation == Some(req.generation)
                    && state
                        .freeform_sphere_preview
                        .as_ref()
                        .is_some_and(|preview| {
                            preview.request == **req
                                && matches!(preview.result, GuiFreeformSpherePreview::Ready)
                        })
            }
        }
    }
}
