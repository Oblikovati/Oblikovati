// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI action, request, pick, and preview types for Part Freeform Torus (#3918).
use crate::declarative::view_models::feature::{MAX_TORUS_FACES, MIN_TORUS_FACES};
use crate::{GuiFreeformBoxPickTarget, GuiOriginPlaneKind};
use oblikovati_foundation::{DatumFeatureId as FeatureId, WorkPlaneReference};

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

crate::feature_properties::freeform_macros::impl_freeform_primitive_action_enabled! {
    GuiFreeformTorusAction,
    preview_field: freeform_torus_preview,
    preview_ty: GuiFreeformTorusPreview,
    valid_req: |req| req.radius_cm.is_finite()
        && req.ring_cm.is_finite()
        && req.ring_cm > 1.0e-5
        && req.radius_cm > req.ring_cm + 1.0e-5
        && (MIN_TORUS_FACES..=MAX_TORUS_FACES).contains(&req.radius_faces)
        && (MIN_TORUS_FACES..=MAX_TORUS_FACES).contains(&req.ring_faces)
}
