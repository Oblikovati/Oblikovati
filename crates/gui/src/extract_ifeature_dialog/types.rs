// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI types and actions for Part Author Extract iFeature (#3918).
use crate::{GuiAuthoringContext, GuiCommandState};
use oblikovati_foundation::DatumFeatureId as FeatureId;

/// Type of reusable iFeature being extracted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiExtractIFeatureMode {
    #[default]
    Standard,
    SheetMetalPunch,
}

/// One model parameter owned by a selected feature in Extract iFeature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiExtractFeatureParameter {
    pub parameter_id: u64,
    pub name: String,
    pub expression: String,
    pub value_display: String,
    pub default_prompt: String,
}

/// One position geometry row derived from selected features.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiExtractPositionGeometry {
    pub name: String,
    pub prompt: String,
}

/// One feature entry in the Extract iFeature selected-features tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiExtractFeatureNode {
    pub feature_id: FeatureId,
    pub name: String,
    pub kind: String,
    pub parameters: Vec<GuiExtractFeatureParameter>,
    pub position_geometry: Vec<GuiExtractPositionGeometry>,
    pub punch_eligible: bool,
    pub punch_reason: Option<String>,
}

/// One exposed size parameter row in Extract iFeature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiExtractSizeParameter {
    pub name: String,
    pub value: String,
    pub limit: String,
    pub prompt: String,
}

/// Feature pick routed from Model Browser or viewport into Extract iFeature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiExtractIFeaturePick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub node: GuiExtractFeatureNode,
}

/// Snapshot of the Extract iFeature dialog state published for owner & test inspection.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiExtractIFeatureState {
    pub document: u64,
    pub generation: u64,
    pub mode: GuiExtractIFeatureMode,
    pub selected_features: Vec<String>,
    pub size_parameters: Vec<GuiExtractSizeParameter>,
    pub position_geometry: Vec<GuiExtractPositionGeometry>,
    pub save_enabled: bool,
    pub punch_warning_open: bool,
    pub save_as_open: bool,
}

/// Request to write an extracted `.oif` iFeature file to disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiExtractIFeatureSaveRequest {
    pub document: u64,
    pub generation: u64,
    pub path: String,
    pub mode: GuiExtractIFeatureMode,
    pub selected_features: Vec<String>,
    pub size_parameters: Vec<GuiExtractSizeParameter>,
    pub position_geometry: Vec<GuiExtractPositionGeometry>,
    pub punch_id: String,
    pub custom_depth: String,
    pub simplified_representation: String,
}

/// Actions emitted by the Extract iFeature dialog and ribbon/command search.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiExtractIFeatureAction {
    Open,
    Clear,
    SyncState(Box<GuiExtractIFeatureState>),
    Save(Box<GuiExtractIFeatureSaveRequest>),
}

impl GuiExtractIFeatureAction {
    /// True when Extract iFeature is available in the active Part workspace.
    pub fn enabled(&self, state: &GuiCommandState) -> bool {
        match self {
            Self::Clear => true,
            Self::Open | Self::SyncState(_) | Self::Save(_) => {
                state.authoring == GuiAuthoringContext::Part
                    && state.document.is_some()
                    && !state.transaction_open
            }
        }
    }
}
