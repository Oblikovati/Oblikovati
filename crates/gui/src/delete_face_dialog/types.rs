// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI contract types for the Part Modify Delete Face Properties panel (#3918).
use oblikovati_foundation::DatumFeatureId as FeatureId;

/// Saved authored settings of an existing Delete Face feature for browser Edit Feature hydration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiDeleteFaceEditSeed {
    pub body: Vec<u8>,
    pub faces: Vec<Vec<u8>>,
    pub heal_remaining_faces: bool,
    pub select_lump_or_void: bool,
}

/// Generation-scoped viewport face pick resolved by the desktop owner for Delete Face.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiDeleteFacePick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub body: Vec<u8>,
    pub face: Vec<u8>,
}

/// Generation-scoped Delete Face create/edit draft sent from the Properties panel to the owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiDeleteFaceRequest {
    pub document: u64,
    pub generation: u64,
    pub feature: Option<FeatureId>,
    pub body: Option<Vec<u8>>,
    pub faces: Vec<Vec<u8>>,
    pub heal_remaining_faces: bool,
    pub select_lump_or_void: bool,
    pub preview_hidden: bool,
}

/// Owner evaluation outcome for a Delete Face preview request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiDeleteFacePreview {
    Incomplete,
    Ready,
    Failed(String),
}

/// Active Delete Face preview state synchronized from the desktop owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiDeleteFacePreviewState {
    pub request: GuiDeleteFaceRequest,
    pub result: GuiDeleteFacePreview,
}

/// Shell actions for opening, previewing, and committing a Part Modify Delete Face feature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiDeleteFaceAction {
    Open,
    OpenEdit(FeatureId),
    Clear,
    Preview(Box<GuiDeleteFaceRequest>),
    Commit(Box<GuiDeleteFaceRequest>),
}

crate::feature_properties::part_dialog_macros::impl_part_action_enabled_commit_gated! {
    GuiDeleteFaceAction,
    open_gated: true,
    edits_field: delete_face_edits,
    preview_field: delete_face_preview,
    ready_pat: GuiDeleteFacePreview::Ready,
    avail_field: fillet_available,
    passthrough: []
}
