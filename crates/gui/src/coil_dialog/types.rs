// SPDX-License-Identifier: GPL-2.0-only
//! Public state and action types for the dockable Coil Properties panel.
use crate::declarative::view_models::feature::{CoilAxisSource, CoilHandedness, CoilMethod};
use crate::feature_properties::FeatureOutputMode;
use oblikovati_foundation::DatumFeatureId as FeatureId;

/// Authored Coil options shown when reopening an existing Coil feature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiCoilEditSeed {
    pub axis: Option<CoilAxisSource>,
    pub axis_reversed: bool,
    pub method: CoilMethod,
    pub pitch: String,
    pub revolutions: String,
    pub height: String,
    pub taper: String,
    pub handedness: CoilHandedness,
    pub close_start: bool,
    pub start_flat: String,
    pub start_transition: String,
    pub close_end: bool,
    pub end_flat: String,
    pub end_transition: String,
    pub output: FeatureOutputMode,
}

impl Default for GuiCoilEditSeed {
    fn default() -> Self {
        Self {
            axis: None,
            axis_reversed: false,
            method: CoilMethod::PitchAndRevolution,
            pitch: "15 mm".into(),
            revolutions: "2.5".into(),
            height: "37.5 mm".into(),
            taper: "0 deg".into(),
            handedness: CoilHandedness::Left,
            close_start: false,
            start_flat: "90 deg".into(),
            start_transition: "90 deg".into(),
            close_end: false,
            end_flat: "90 deg".into(),
            end_transition: "90 deg".into(),
            output: FeatureOutputMode::NewSolid,
        }
    }
}

/// Exact draft request sent from GUI to the desktop geometry owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiCoilRequest {
    pub document: u64,
    pub generation: u64,
    pub feature: Option<FeatureId>,
    pub profile_cleared: bool,
    pub axis: Option<CoilAxisSource>,
    pub axis_reversed: bool,
    pub method: CoilMethod,
    pub pitch: String,
    pub revolutions: String,
    pub height: String,
    pub taper: String,
    pub handedness: CoilHandedness,
    pub close_start: bool,
    pub start_flat: String,
    pub start_transition: String,
    pub close_end: bool,
    pub end_flat: String,
    pub end_transition: String,
    pub output: FeatureOutputMode,
    pub preview_hidden: bool,
}

/// Geometry owner's certification result for a Coil draft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiCoilPreview {
    Ready,
    MissingProfile,
    MissingAxis,
    UnchangedCut(String),
    Failed(String),
}

/// Last certified or declined Coil draft state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiCoilPreviewState {
    pub request: GuiCoilRequest,
    pub result: GuiCoilPreview,
}

/// Actions emitted by the Coil ribbon button and Properties window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiCoilAction {
    Open,
    OpenEdit(FeatureId),
    Preview(Box<GuiCoilRequest>),
    Clear,
    Commit(Box<GuiCoilRequest>),
}

crate::feature_properties::part_dialog_macros::impl_part_action_enabled! {
    GuiCoilAction,
    check_commit_gen: true,
    edits_field: coil_edits,
    preview_field: coil_preview,
    ready_pat: GuiCoilPreview::Ready,
    avail_field: certified_part_feature_available,
    passthrough: []
}
