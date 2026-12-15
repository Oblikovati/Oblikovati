// SPDX-License-Identifier: GPL-2.0-only
//! Public state and action types for the dockable Rib Properties panel.
use crate::declarative::view_models::feature::{RibDirection, RibThickenSide, RibThicknessPlane};
use oblikovati_foundation::{
    DatumFeatureId as FeatureId, DocumentSketchId, SketchLocalEntityId as SketchEntityId,
};

/// Visible unconsumed sketch offering open line curves for a Rib profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiRibSketchCandidate {
    pub sketch: DocumentSketchId,
    pub name: String,
    pub curves: Vec<SketchEntityId>,
}

/// Authored Rib options shown when reopening an existing Rib feature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiRibEditSeed {
    pub sketch: Option<DocumentSketchId>,
    pub profile_curves: Vec<SketchEntityId>,
    pub thickness: String,
    pub depth: String,
    pub to_next: bool,
    pub direction: RibDirection,
    pub flip_direction: bool,
    pub thicken_side: RibThickenSide,
    pub extend_profile: bool,
    pub draft: String,
    pub thickness_plane: RibThicknessPlane,
    pub target_body: Option<String>,
}

impl Default for GuiRibEditSeed {
    fn default() -> Self {
        Self {
            sketch: None,
            profile_curves: Vec::new(),
            thickness: "1 mm".into(),
            depth: "5 mm".into(),
            to_next: true,
            direction: RibDirection::ParallelToSketchPlane,
            flip_direction: false,
            thicken_side: RibThickenSide::Symmetric,
            extend_profile: true,
            draft: "0 deg".into(),
            thickness_plane: RibThicknessPlane::AtTop,
            target_body: None,
        }
    }
}

/// Exact draft request sent from GUI to the desktop geometry owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiRibRequest {
    pub document: u64,
    pub generation: u64,
    pub feature: Option<FeatureId>,
    pub sketch: Option<DocumentSketchId>,
    pub profile_curves: Vec<SketchEntityId>,
    pub thickness: String,
    pub depth: String,
    pub to_next: bool,
    pub direction: RibDirection,
    pub flip_direction: bool,
    pub thicken_side: RibThickenSide,
    pub extend_profile: bool,
    pub draft: String,
    pub thickness_plane: RibThicknessPlane,
    pub target_body: Option<String>,
    pub preview_hidden: bool,
}

/// Geometry owner's certification result for a Rib draft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiRibPreview {
    Ready,
    MissingProfile,
    MissingSolid,
    RangeError(String),
    Failed(String),
}

/// Last certified or declined Rib draft state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiRibPreviewState {
    pub request: GuiRibRequest,
    pub result: GuiRibPreview,
}

/// Actions emitted by the Rib ribbon button and Properties window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiRibAction {
    Open,
    OpenEdit(FeatureId),
    Preview(Box<GuiRibRequest>),
    Clear,
    Commit(Box<GuiRibRequest>),
}

crate::feature_properties::part_dialog_macros::impl_part_action_enabled! {
    GuiRibAction,
    check_commit_gen: true,
    edits_field: rib_edits,
    preview_field: rib_preview,
    ready_pat: GuiRibPreview::Ready,
    avail_field: certified_part_feature_available,
    passthrough: []
}
