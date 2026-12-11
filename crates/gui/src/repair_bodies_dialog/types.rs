// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI types, actions, and state snapshots for Part Surface Repair Bodies (#3918).
use crate::{GuiAuthoringContext, GuiCommandState};
use oblikovati_foundation::DatumFeatureId as FeatureId;
use oblikovati_model::feature::repair_bodies::RepairBodyStatus;

/// Active tool dialog inside the Repair environment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiRepairToolKind {
    #[default]
    None,
    FindErrors,
    HealErrors,
    Unstitch,
    Stitch,
    TransferSurface,
    ReverseNormal,
    EditRegions,
    ExtractLoop,
    IntersectFace,
    BoundaryTrim,
    ExtendFaces,
    BoundaryPatch,
}

/// Selection mode in the Repair `Reverse Normal` tool.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiRepairReverseMode {
    #[default]
    Face,
    Lump,
}

/// Selection mode in the Repair `Stitch` tool.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiRepairStitchMode {
    #[default]
    Surface,
    Body,
}

/// Target mode in the Repair `Intersect Face` tool.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiRepairIntersectTarget {
    #[default]
    Face,
    Body,
}

/// Method choice in the Repair `Intersect Face` tool.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiRepairIntersectMethod {
    #[default]
    Trim,
    Split,
}

/// Screen-space projected normal direction arrow for `Reverse Normal` viewport feedback.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuiRepairNormalArrow {
    pub origin_3d: [f64; 3],
    pub origin_px: [f32; 2],
    pub tip_px: [f32; 2],
    pub normal_3d: [f64; 3],
}

/// Browser seed for a persisted `Repaired Geometry` feature node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiRepairBodiesEntrySeed {
    pub feature: FeatureId,
    pub body_name: String,
    pub status: RepairBodyStatus,
}

/// Latest viewport or browser selection attempt routed to the `Repair Bodies` entry dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiRepairBodiesPick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub qualifying_body: Option<(Vec<u8>, String)>,
}

/// Live state snapshot while the Repair environment is active on a `Repaired Geometry` feature.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiRepairEnvironmentState {
    pub document: u64,
    pub feature: FeatureId,
    pub feature_name: String,
    pub body_name: String,
    pub body_key: Vec<u8>,
    pub is_surface: bool,
    pub status: RepairBodyStatus,
    pub active_tool: GuiRepairToolKind,
    pub reverse_mode: GuiRepairReverseMode,
    pub selected_face_index: Option<usize>,
    pub selected_face_key: Option<Vec<u8>>,
    pub normal_arrow: Option<GuiRepairNormalArrow>,
    pub find_errors_selected_bodies: usize,
    pub last_find_errors_issues: Option<usize>,
    pub heal_selected_bodies: usize,
    pub heal_allowable_change_mm: f64,
    pub heal_analyzed_fixed: Option<(usize, f64)>,
    pub stitch_mode: GuiRepairStitchMode,
    pub stitch_body_selected: bool,
    pub patch_edges: Vec<Vec<u8>>,
    pub patch_auto_edge_chain: bool,
    pub patch_preview_active: bool,
    pub status_prompt: Option<String>,
}

/// GUI shell actions emitted by `Repair Bodies` and the `Repair` environment ribbon/dialogs.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiRepairBodiesAction {
    /// Open the `Repair Bodies` dialog from `3D Model > Surface`.
    Open,
    /// Cancel/close the `Repair Bodies` entry dialog and clear picking state.
    Clear,
    /// Attempt to select a browser body while `Repair Bodies` is open.
    TrySelectBody { document: u64, feature: FeatureId },
    /// Accept the selected qualifying body to create `Repaired Geometry1` and enter Repair.
    Commit {
        document: u64,
        generation: u64,
        source_body: Vec<u8>,
        source_name: String,
    },
    /// Enter the Repair environment for an existing `Repaired Geometry` feature (e.g. double-click).
    EnterEnvironment(FeatureId),
    /// Finish Repair and return to the 3D Model environment.
    FinishRepair,
    /// Open one of the Repair environment tool dialogs.
    OpenTool(GuiRepairToolKind),
    /// Close the active Repair tool dialog and clear transient previews.
    CloseTool,
    /// Select all repair bodies inside Find Errors.
    FindErrorsSelectAll,
    /// Run Find Errors diagnostics on the selected repair bodies.
    FindErrorsRun,
    /// Apply Unstitch on the selected planar face(s) and clear selection.
    UnstitchApply,
    /// Switch Stitch selection mode (`Surface` vs `Body`).
    StitchSetMode(GuiRepairStitchMode),
    /// Select the repair body inside Stitch.
    StitchSelectBody,
    /// Commit Stitch into a watertight solid (`Base3`).
    StitchCommit,
    /// Switch Reverse Normal selection mode (`Face` vs `Lump`).
    ReverseSetMode(GuiRepairReverseMode),
    /// Apply Reverse Normal to the currently selected face (keeping it selected).
    ReverseApply,
    /// Select the repair body inside Heal Errors.
    HealSelectBody,
    /// Analyze Heal Errors at the given allowable change (mm).
    HealAnalyze { allowable_change_mm: f64 },
    /// Commit Heal Errors at the given allowable change (mm) and close dialog.
    HealCommit { allowable_change_mm: f64 },
    /// Toggle Automatic Edge Chain in Repair Boundary Patch.
    PatchSetAutoEdgeChain(bool),
    /// Cancel Repair Boundary Patch, closing dialog and clearing preview.
    PatchCancel,
}

impl GuiRepairBodiesAction {
    /// Check whether this Repair Bodies / Repair Environment action is enabled.
    pub fn enabled(&self, state: &GuiCommandState) -> bool {
        let part_ready = state.document.is_some()
            && state.document_type == Some(oblikovati_api::types::DOCUMENT_PART)
            && state.authoring == GuiAuthoringContext::Part
            && !state.transaction_open;
        match self {
            Self::Clear | Self::CloseTool | Self::PatchCancel => true,
            Self::Open => part_ready && state.certified_part_feature_available,
            Self::TrySelectBody { document, .. } => part_ready && state.document == Some(*document),
            Self::Commit {
                document,
                generation,
                source_body,
                ..
            } => {
                part_ready
                    && state.document == Some(*document)
                    && state.document_generation == Some(*generation)
                    && !source_body.is_empty()
            }
            Self::EnterEnvironment(feature) => {
                part_ready
                    && state
                        .browser
                        .as_ref()
                        .is_some_and(|b| b.repair_bodies_entries.contains_key(feature))
            }
            Self::FinishRepair
            | Self::OpenTool(_)
            | Self::FindErrorsSelectAll
            | Self::FindErrorsRun
            | Self::UnstitchApply
            | Self::StitchSetMode(_)
            | Self::StitchSelectBody
            | Self::StitchCommit
            | Self::ReverseSetMode(_)
            | Self::ReverseApply
            | Self::HealSelectBody
            | Self::HealAnalyze { .. }
            | Self::HealCommit { .. }
            | Self::PatchSetAutoEdgeChain(_) => part_ready && state.repair_environment.is_some(),
        }
    }
}
