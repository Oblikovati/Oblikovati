// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI action, request, pick, and preview types for Part Freeform Cylinder (#3918).
use crate::GuiOriginPlaneKind;
use crate::declarative::view_models::feature::{
    FreeformCylinderDirection, MIN_CYLINDER_DIAMETER_FACES,
};
use oblikovati_foundation::{DatumFeatureId as FeatureId, WorkPlaneReference};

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

crate::feature_properties::freeform_macros::impl_freeform_primitive_action_enabled! {
    GuiFreeformCylinderAction,
    preview_field: freeform_cylinder_preview,
    preview_ty: GuiFreeformCylinderPreview,
    valid_req: |req| req.radius_cm.is_finite()
        && req.radius_cm > 0.0
        && req.height_cm.is_finite()
        && req.height_cm > 0.0
        && req.diameter_faces >= MIN_CYLINDER_DIAMETER_FACES
        && req.height_faces >= 1
}
