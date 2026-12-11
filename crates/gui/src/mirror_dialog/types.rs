// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI contract types for the Part Pattern Mirror Properties panel (#3918).
pub use crate::declarative::view_models::feature::{
    MirrorComputeMethod as GuiMirrorComputeMethod, MirrorMode as GuiMirrorMode,
    MirrorOriginPlane as GuiMirrorOriginPlane, MirrorPlaneRef as GuiMirrorPlaneRef,
    MirrorSolidOperation as GuiMirrorSolidOperation,
};
use oblikovati_foundation::DatumFeatureId as FeatureId;

/// Active selection target inside the Mirror Properties panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiMirrorPickTarget {
    #[default]
    Features,
    Solids,
    MirrorPlane,
    Surfaces,
}

/// One typed entity picked from the Model Browser or 3D viewport for Mirror.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiMirrorPickKind {
    Feature(FeatureId),
    Solid {
        body: Vec<u8>,
        label: String,
    },
    Surface(FeatureId),
    Plane {
        plane_ref: GuiMirrorPlaneRef,
        origin: [f64; 3],
        normal: [f64; 3],
        label: String,
    },
}

/// Generation-scoped pick event delivered from the desktop owner to the Mirror panel.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiMirrorPick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub kind: GuiMirrorPickKind,
}

/// Saved authored settings of an existing Mirror feature for Edit Feature hydration.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiMirrorEditSeed {
    pub mode: GuiMirrorMode,
    pub sources: Vec<FeatureId>,
    pub target_body: Option<Vec<u8>>,
    pub target_body_label: Option<String>,
    pub origin: [f64; 3],
    pub normal: [f64; 3],
    pub plane_ref: Option<GuiMirrorPlaneRef>,
    pub plane_label: String,
    pub remove_original: bool,
    pub solid_operation: GuiMirrorSolidOperation,
    pub compute_method: GuiMirrorComputeMethod,
    pub included_surfaces: Vec<FeatureId>,
}

/// Generation-scoped Mirror create/edit draft sent from the Properties panel to the owner.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiMirrorRequest {
    pub document: u64,
    pub generation: u64,
    pub feature: Option<FeatureId>,
    pub mode: GuiMirrorMode,
    pub sources: Vec<FeatureId>,
    pub target_body: Option<Vec<u8>>,
    pub plane_ref: Option<GuiMirrorPlaneRef>,
    pub origin: Option<[f64; 3]>,
    pub normal: Option<[f64; 3]>,
    pub remove_original: bool,
    pub solid_operation: GuiMirrorSolidOperation,
    pub compute_method: GuiMirrorComputeMethod,
    pub included_surfaces: Vec<FeatureId>,
    pub preview_hidden: bool,
}

/// Owner evaluation outcome for a Mirror preview request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiMirrorPreview {
    Incomplete,
    Ready,
    Failed(String),
}

/// Active Mirror preview state synchronized from the desktop owner.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiMirrorPreviewState {
    pub request: GuiMirrorRequest,
    pub result: GuiMirrorPreview,
}

/// Shell actions for opening, picking, previewing, and committing a Part Pattern Mirror feature.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiMirrorAction {
    Open,
    OpenEdit(FeatureId),
    Clear,
    SetPickTarget(GuiMirrorPickTarget),
    Preview(Box<GuiMirrorRequest>),
    Commit(Box<GuiMirrorRequest>),
}

crate::feature_properties::part_dialog_macros::impl_part_action_enabled! {
    GuiMirrorAction,
    edits_field: mirror_edits,
    preview_field: mirror_preview,
    ready_pat: GuiMirrorPreview::Ready,
    avail_field: certified_part_feature_available,
    passthrough: [Self::SetPickTarget(_)]
}
