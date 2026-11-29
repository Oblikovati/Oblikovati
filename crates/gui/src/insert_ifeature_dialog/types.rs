// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI types and actions for Part Manage Insert iFeature (#3918).
use crate::{GuiAuthoringContext, GuiCommandState};

/// Active page of the Insert iFeature placement wizard.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiInsertIFeatureStep {
    #[default]
    SelectFile,
    Position,
    Size,
    PrecisePos,
}

/// Completion option on the Precise Pos. page of Insert iFeature.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiInsertIFeatureCompletionMode {
    ActivateSketchEdit,
    #[default]
    DoNotActivateSketchEdit,
}

/// One editable size parameter row displayed on the Size page of Insert iFeature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiInsertIFeatureSizeRow {
    pub name: String,
    pub value: String,
    pub limit: String,
    pub prompt: String,
}

/// One position geometry prompt loaded from the `.oif` package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiInsertIFeaturePositionRow {
    pub name: String,
    pub prompt: String,
}

/// Planar face pick routed from the viewport into Insert iFeature Position step.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiInsertIFeatureFacePick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub face_key: Vec<u8>,
    pub face_label: String,
    pub face_span_cm: [f64; 2],
    pub host_thickness_cm: f64,
}

/// Kind of Insert iFeature error modal (determines its dismissal button label).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiInsertIFeatureErrorKind {
    #[default]
    PlacementFailed,
    UpdateFailed,
}

impl GuiInsertIFeatureErrorKind {
    /// Dismissal button label shown in the Insert iFeature error modal.
    pub fn dismiss_label(self) -> &'static str {
        match self {
            Self::PlacementFailed => "Cancel",
            Self::UpdateFailed => "OK",
        }
    }
}

/// Placement or update failure notification sent from `DesktopOwner` back to Insert iFeature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiInsertIFeatureError {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub kind: GuiInsertIFeatureErrorKind,
    pub headline: String,
    pub cause: String,
}

/// Snapshot of the Insert iFeature wizard state published for owner & test inspection.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiInsertIFeatureState {
    pub document: u64,
    pub generation: u64,
    pub step: GuiInsertIFeatureStep,
    pub open_dialog_open: bool,
    pub selected_file: Option<String>,
    pub selected_filename: Option<String>,
    pub preview_visible: bool,
    pub sketch_plane_ready: bool,
    pub placement_preview_active: bool,
    pub size_parameters: Vec<GuiInsertIFeatureSizeRow>,
    pub completion_mode: GuiInsertIFeatureCompletionMode,
    pub error_open: bool,
    pub error_message: Option<String>,
}

/// Request sent to `DesktopOwner` to preview or finish iFeature placement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiInsertIFeaturePlacementRequest {
    pub document: u64,
    pub generation: u64,
    pub package_path: String,
    pub face_key: Vec<u8>,
    pub size_parameters: Vec<GuiInsertIFeatureSizeRow>,
    pub completion_mode: GuiInsertIFeatureCompletionMode,
}

/// Actions emitted by the Insert iFeature ribbon/command-search entry and placement wizard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiInsertIFeatureAction {
    Open,
    OpenCatalog(String),
    Clear,
    SyncState(Box<GuiInsertIFeatureState>),
    PreviewPlacement(Box<GuiInsertIFeaturePlacementRequest>),
    Refresh(Box<GuiInsertIFeaturePlacementRequest>),
    Finish(Box<GuiInsertIFeaturePlacementRequest>),
    DismissError,
}

impl GuiInsertIFeatureAction {
    /// True when Insert iFeature is available in the active Part workspace.
    pub fn enabled(&self, state: &GuiCommandState) -> bool {
        match self {
            Self::Clear | Self::DismissError => true,
            Self::Open
            | Self::OpenCatalog(_)
            | Self::SyncState(_)
            | Self::PreviewPlacement(_)
            | Self::Refresh(_)
            | Self::Finish(_) => {
                state.authoring == GuiAuthoringContext::Part
                    && state.document.is_some()
                    && !state.transaction_open
            }
        }
    }
}
