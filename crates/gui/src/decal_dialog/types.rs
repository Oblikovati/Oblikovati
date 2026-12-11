// SPDX-License-Identifier: GPL-2.0-only
//! Public state and action types for the dockable Decal Properties panel.
use oblikovati_foundation::{
    DatumFeatureId as FeatureId, DocumentSketchId, SketchLocalEntityId as SketchEntityId,
};

/// Visible 2D sketch image eligible as a Decal source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiDecalImageCandidate {
    pub sketch: DocumentSketchId,
    pub sketch_name: String,
    pub image: SketchEntityId,
    pub reference: String,
}

/// Authored Decal options shown when reopening an existing Decal feature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiDecalEditSeed {
    pub sketch: Option<DocumentSketchId>,
    pub image: Option<SketchEntityId>,
    pub target_face: Option<Vec<u8>>,
    pub target_body: Option<String>,
    pub chain_faces: bool,
    pub wrap_to_face: bool,
    pub wrap_to_face_available: bool,
}

impl Default for GuiDecalEditSeed {
    fn default() -> Self {
        Self {
            sketch: None,
            image: None,
            target_face: None,
            target_body: None,
            chain_faces: true,
            wrap_to_face: false,
            wrap_to_face_available: false,
        }
    }
}

/// Exact draft request sent from GUI to the desktop geometry owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiDecalRequest {
    pub document: u64,
    pub generation: u64,
    pub feature: Option<FeatureId>,
    pub sketch: Option<DocumentSketchId>,
    pub image: Option<SketchEntityId>,
    pub target_face: Option<Vec<u8>>,
    pub target_body: Option<String>,
    pub chain_faces: bool,
    pub wrap_to_face: bool,
    pub preview_hidden: bool,
}

/// Geometry owner's certification result for a Decal draft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiDecalPreview {
    Ready,
    Incomplete,
    Failed(String),
}

/// Last certified or declined Decal draft state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiDecalPreviewState {
    pub request: GuiDecalRequest,
    pub wrap_to_face_available: bool,
    pub result: GuiDecalPreview,
}

/// Actions emitted by the Decal ribbon button and Properties window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiDecalAction {
    Open,
    OpenEdit(FeatureId),
    Preview(Box<GuiDecalRequest>),
    Clear,
    Commit(Box<GuiDecalRequest>),
}

crate::feature_properties::part_dialog_macros::impl_part_action_enabled! {
    GuiDecalAction,
    check_commit_gen: true,
    edits_field: decal_edits,
    preview_field: decal_preview,
    ready_pat: GuiDecalPreview::Ready,
    avail_field: certified_part_feature_available,
    passthrough: []
}
