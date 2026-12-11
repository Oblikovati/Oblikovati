// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI contract types for the Part Modify Thicken/Offset Properties panel (#3918).
use crate::declarative::view_models::feature::{
    ThickenApproximationTolerance, ThickenApproximationType, ThickenBoolean, ThickenDirection,
    ThickenOutputMode,
};
use oblikovati_foundation::DatumFeatureId as FeatureId;

/// Saved authored settings of an existing Thicken/Offset feature for browser Edit Feature hydration.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiThickenOffsetEditSeed {
    pub target_body: Vec<u8>,
    pub faces: Vec<Vec<u8>>,
    pub output: ThickenOutputMode,
    /// Saved distance in model units (cm).
    pub distance: f64,
    pub direction: ThickenDirection,
    pub boolean: ThickenBoolean,
    pub automatic_face_chain: bool,
    pub automatic_blending: bool,
    pub allow_approximation: bool,
    pub approximation_type: ThickenApproximationType,
    pub approximation_tolerance: ThickenApproximationTolerance,
    pub approximation_percent: Option<f64>,
}

/// Generation-scoped viewport face pick resolved by the desktop owner for Thicken/Offset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiThickenOffsetPick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub target_body: Vec<u8>,
    pub faces: Vec<Vec<u8>>,
}

/// Generation-scoped Thicken/Offset create/edit draft sent from the Properties panel to the owner.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiThickenOffsetRequest {
    pub document: u64,
    pub generation: u64,
    pub feature: Option<FeatureId>,
    pub target_body: Option<Vec<u8>>,
    pub faces: Vec<Vec<u8>>,
    pub output: ThickenOutputMode,
    /// Parsed distance in model units (cm) when valid, else None.
    pub distance: Option<f64>,
    pub direction: ThickenDirection,
    pub boolean: ThickenBoolean,
    pub automatic_face_chain: bool,
    pub automatic_blending: bool,
    pub allow_approximation: bool,
    pub approximation_type: ThickenApproximationType,
    pub approximation_tolerance: ThickenApproximationTolerance,
    pub approximation_percent: Option<f64>,
    pub approximation_valid: bool,
    pub preview_hidden: bool,
}

/// Owner evaluation outcome for a Thicken/Offset preview request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiThickenOffsetPreview {
    Incomplete,
    Ready,
    Failed(String),
}

/// Active Thicken/Offset preview state synchronized from the desktop owner.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiThickenOffsetPreviewState {
    pub request: GuiThickenOffsetRequest,
    pub result: GuiThickenOffsetPreview,
}

/// Shell actions for opening, picking, previewing, and committing a Part Modify Thicken/Offset feature.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiThickenOffsetAction {
    Open,
    OpenEdit(FeatureId),
    Clear,
    SetAutomaticFaceChain(bool),
    Preview(Box<GuiThickenOffsetRequest>),
    Commit(Box<GuiThickenOffsetRequest>),
}

crate::feature_properties::part_dialog_macros::impl_part_action_enabled_commit_gated! {
    GuiThickenOffsetAction,
    open_gated: false,
    edits_field: thicken_offset_edits,
    preview_field: thicken_offset_preview,
    ready_pat: GuiThickenOffsetPreview::Ready,
    avail_field: fillet_available,
    passthrough: [Self::SetAutomaticFaceChain(_)],
    commit_guard: |request: &GuiThickenOffsetRequest| request.distance.is_some() && request.approximation_valid
}
