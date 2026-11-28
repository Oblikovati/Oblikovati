// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI action, request, pick, and preview types for Part Freeform Cylinder (#3918).
use crate::{GuiAuthoringContext, GuiCommandState, GuiOriginPlaneKind};
use oblikovati_model::feature::{
    FeatureId,
    freeform::{FreeformCylinderDirection, MIN_CYLINDER_DIAMETER_FACES},
    work_plane::WorkPlaneReference,
};

/// Active picking target inside the Freeform Cylinder dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformCylinderPickTarget {
    #[default]
    Plane,
    Center,
}

/// Live or committed Freeform Cylinder request sent from the Cylinder dialog to `DesktopOwner`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformCylinderRequest {
    pub document: u64,
    pub generation: u64,
    pub form_id: Option<FeatureId>,
    pub plane: WorkPlaneReference,
    pub center_cm: [f64; 2],
    pub radius_cm: f64,
    pub height_cm: f64,
    pub diameter_faces: u32,
    pub height_faces: u32,
    pub direction: FreeformCylinderDirection,
    pub capped: bool,
    pub symmetry_x: bool,
    pub symmetry_y: bool,
    pub symmetry_z: bool,
}

/// Preview status published by `DesktopOwner` for the active Freeform Cylinder draft.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformCylinderPreview {
    Ready,
    Incomplete,
    Failed(String),
}

/// Generation-scoped preview snapshot consumed by `FreeformCylinderDialog`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformCylinderPreviewState {
    pub request: GuiFreeformCylinderRequest,
    pub result: GuiFreeformCylinderPreview,
}

/// Plane or center pick delivered from `DesktopOwner` to `FreeformCylinderDialog`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformCylinderPick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub plane: Option<(WorkPlaneReference, String)>,
    pub center_cm: Option<[f64; 2]>,
}

/// Typed GUI actions for the Freeform Cylinder command.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformCylinderAction {
    Open,
    SetPickTarget(GuiFreeformCylinderPickTarget),
    PickOriginPlane(GuiOriginPlaneKind),
    Preview(Box<GuiFreeformCylinderRequest>),
    Commit(Box<GuiFreeformCylinderRequest>),
    Clear,
}

impl GuiFreeformCylinderAction {
    /// Whether this Freeform Cylinder action is enabled in the current authoring context.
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
                    && req.height_cm.is_finite()
                    && req.height_cm > 0.0
                    && req.diameter_faces >= MIN_CYLINDER_DIAMETER_FACES
                    && req.height_faces >= 1
            }
            Self::Commit(req) => {
                ready
                    && state.document == Some(req.document)
                    && state.document_generation == Some(req.generation)
                    && state
                        .freeform_cylinder_preview
                        .as_ref()
                        .is_some_and(|preview| {
                            preview.request == **req
                                && matches!(preview.result, GuiFreeformCylinderPreview::Ready)
                        })
            }
        }
    }
}
