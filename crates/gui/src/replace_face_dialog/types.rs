// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI contract types for the Part Surface Replace Face Properties panel (#3918).
use crate::declarative::view_models::feature::ReplaceFaceTarget;
use oblikovati_foundation::DatumFeatureId as FeatureId;

/// Active face-selection target in the Replace Face Properties panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiReplaceFacePickMode {
    #[default]
    ExistingFaces,
    NewFaces,
}

/// Saved authored settings of an existing Replace Face feature for browser Edit Feature hydration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiReplaceFaceEditSeed {
    pub body: Vec<u8>,
    pub existing_faces: Vec<Vec<u8>>,
    pub new_faces: Vec<ReplaceFaceTarget>,
    pub automatic_face_chain: bool,
}

/// Generation-scoped viewport face pick resolved by the desktop owner for Replace Face.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiReplaceFacePick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub body: Vec<u8>,
    pub faces: Vec<Vec<u8>>,
    pub is_surface: bool,
}

/// Generation-scoped Replace Face create/edit draft sent from the Properties panel to the owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiReplaceFaceRequest {
    pub document: u64,
    pub generation: u64,
    pub feature: Option<FeatureId>,
    pub body: Option<Vec<u8>>,
    pub existing_faces: Vec<Vec<u8>>,
    pub new_faces: Vec<ReplaceFaceTarget>,
    pub automatic_face_chain: bool,
    pub preview_hidden: bool,
}

/// Owner evaluation outcome for a Replace Face preview request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiReplaceFacePreview {
    Incomplete,
    Ready,
    Failed(String),
}

/// Active Replace Face preview state synchronized from the desktop owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiReplaceFacePreviewState {
    pub request: GuiReplaceFaceRequest,
    pub result: GuiReplaceFacePreview,
}

/// Shell actions for opening, picking, previewing, and committing a Part Surface Replace Face feature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiReplaceFaceAction {
    Open,
    OpenEdit(FeatureId),
    Clear,
    SetPickMode(GuiReplaceFacePickMode),
    SetAutomaticFaceChain(bool),
    Preview(Box<GuiReplaceFaceRequest>),
    Commit(Box<GuiReplaceFaceRequest>),
}

crate::feature_properties::part_dialog_macros::impl_part_action_enabled_commit_gated! {
    GuiReplaceFaceAction,
    open_gated: true,
    edits_field: replace_face_edits,
    preview_field: replace_face_preview,
    ready_pat: GuiReplaceFacePreview::Ready,
    avail_field: fillet_available,
    passthrough: [Self::SetPickMode(_), Self::SetAutomaticFaceChain(_)]
}
