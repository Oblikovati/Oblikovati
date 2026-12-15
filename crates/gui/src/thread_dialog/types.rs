// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI contract types for the Part Modify Thread Properties panel (#3918).
use crate::declarative::view_models::feature::ThreadSpecification;
use oblikovati_foundation::DatumFeatureId as FeatureId;

/// Saved authored settings of an existing Thread feature for browser Edit Feature hydration.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiThreadEditSeed {
    pub body: Vec<u8>,
    pub face: Vec<u8>,
    pub full_depth: bool,
    pub measured_depth_mm: f64,
    pub depth: String,
    pub offset: String,
    pub display_in_model: bool,
    pub spec: ThreadSpecification,
    pub face_conical: bool,
    pub face_internal: bool,
}

/// Generation-scoped viewport face pick resolved by the desktop owner for Thread.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiThreadPick {
    pub document: u64,
    pub generation: u64,
    pub body: Vec<u8>,
    pub face: Vec<u8>,
    pub diameter_mm: f64,
    pub full_depth_mm: f64,
    pub conical: bool,
    pub internal: bool,
}

/// Generation-scoped Thread create/edit draft sent from the Properties panel to the owner.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiThreadRequest {
    pub document: u64,
    pub generation: u64,
    pub feature: Option<FeatureId>,
    pub body: Option<Vec<u8>>,
    pub face: Option<Vec<u8>>,
    pub full_depth: bool,
    pub depth: String,
    pub offset: String,
    pub display_in_model: bool,
    pub spec: ThreadSpecification,
    pub preview_hidden: bool,
}

/// Owner evaluation outcome for a Thread preview request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiThreadPreview {
    Incomplete,
    Ready,
    Failed(String),
}

/// Active Thread preview state synchronized from the desktop owner.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiThreadPreviewState {
    pub request: GuiThreadRequest,
    pub result: GuiThreadPreview,
}

/// Shell actions for opening, previewing, and committing a Part Modify Thread feature.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiThreadAction {
    Open,
    OpenEdit(FeatureId),
    Clear,
    Preview(Box<GuiThreadRequest>),
    Commit(Box<GuiThreadRequest>),
}

crate::feature_properties::part_dialog_macros::impl_part_action_enabled_commit_gated! {
    GuiThreadAction,
    edits_field: thread_edits,
    preview_field: thread_preview,
    ready_pat: GuiThreadPreview::Ready,
    avail_field: fillet_available,
    passthrough: []
}
