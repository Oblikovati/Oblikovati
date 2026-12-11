// SPDX-License-Identifier: GPL-2.0-only
//! Public state and action types for the dockable Emboss Properties panel.
use crate::declarative::view_models::feature::EmbossType;
use oblikovati_foundation::DatumFeatureId as FeatureId;

/// Authored Emboss options shown when reopening an existing Emboss feature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiEmbossEditSeed {
    pub depth: String,
    pub emboss_type: EmbossType,
    pub direction_reversed: bool,
    pub taper: String,
    pub wrap_to_face: bool,
    pub wrap_face: Option<Vec<u8>>,
}

impl Default for GuiEmbossEditSeed {
    fn default() -> Self {
        Self {
            depth: "1 mm".into(),
            emboss_type: EmbossType::EmbossFromFace,
            direction_reversed: false,
            taper: "0,0".into(),
            wrap_to_face: false,
            wrap_face: None,
        }
    }
}

/// Exact draft request sent from GUI to the desktop geometry owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiEmbossRequest {
    pub document: u64,
    pub generation: u64,
    pub feature: Option<FeatureId>,
    pub depth: String,
    pub emboss_type: EmbossType,
    pub direction_reversed: bool,
    pub taper: String,
    pub wrap_to_face: bool,
    pub wrap_face: Option<Vec<u8>>,
    pub preview_hidden: bool,
}

/// Geometry owner's certification result for an Emboss draft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiEmbossPreview {
    Ready,
    OpenLoop(String),
    MissingProfile,
    MissingWrapFace,
    RangeError(String),
    Failed(String),
}

/// Last certified or declined Emboss draft state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiEmbossPreviewState {
    pub request: GuiEmbossRequest,
    pub result: GuiEmbossPreview,
}

/// Actions emitted by the Emboss ribbon button and Properties window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiEmbossAction {
    Open,
    OpenEdit(FeatureId),
    ClearSelectedFace,
    Preview(Box<GuiEmbossRequest>),
    Clear,
    Commit(Box<GuiEmbossRequest>),
}

crate::feature_properties::part_dialog_macros::impl_part_action_enabled! {
    GuiEmbossAction,
    check_commit_gen: true,
    edits_field: emboss_edits,
    preview_field: emboss_preview,
    ready_pat: GuiEmbossPreview::Ready,
    avail_field: certified_part_feature_available,
    passthrough: [],
    extra_arms: |state, _can_start| {
        Self::ClearSelectedFace => state.document.is_some(),
    }
}
