// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI action, request, pick, and preview types for Part Freeform Quadball (#3918).
use crate::GuiOriginPlaneKind;
use crate::declarative::view_models::feature::MIN_QUADBALL_FACES;
use oblikovati_foundation::DatumFeatureId as FeatureId;
use oblikovati_foundation::WorkPlaneReference;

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

crate::feature_properties::freeform_macros::impl_freeform_primitive_action_enabled! {
    GuiFreeformQuadballAction,
    preview_field: freeform_quadball_preview,
    preview_ty: GuiFreeformQuadballPreview,
    valid_req: |req| req.radius_cm.is_finite()
        && req.radius_cm > 0.0
        && req.faces >= MIN_QUADBALL_FACES
}
