// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI contract types for the Part Modify Split Properties panel (#3918).
use crate::declarative::view_models::feature::{SplitKeepSide, SplitMode, SplitTool};
use oblikovati_foundation::DatumFeatureId as FeatureId;

/// Active geometry selector in the Split Properties panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSplitPickMode {
    #[default]
    Tool,
    Target,
}

/// Saved authored settings of an existing Split feature for browser Edit Feature hydration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSplitEditSeed {
    pub mode: SplitMode,
    pub tool: SplitTool,
    pub body: Vec<u8>,
    pub all_faces: bool,
    pub all_faces_count: usize,
    pub faces: Vec<Vec<u8>>,
    pub keep_side: SplitKeepSide,
}

/// One resolved viewport entity pick for the active Split Properties panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiSplitPickKind {
    SketchCurve {
        tool: SplitTool,
        default_body: Option<Vec<u8>>,
        default_face_count: usize,
    },
    WorkPlane(FeatureId),
    Face {
        body: Vec<u8>,
        face: Vec<u8>,
    },
    Solid {
        body: Vec<u8>,
    },
}

/// Generation-scoped viewport pick delivered from the desktop owner to Split.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSplitPick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub kind: GuiSplitPickKind,
}

/// Generation-scoped Split create/edit draft sent from the Properties panel to the owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSplitRequest {
    pub document: u64,
    pub generation: u64,
    pub feature: Option<FeatureId>,
    pub mode: SplitMode,
    pub tool: Option<SplitTool>,
    pub body: Option<Vec<u8>>,
    pub all_faces: bool,
    pub faces: Vec<Vec<u8>>,
    pub keep_side: SplitKeepSide,
    pub preview_hidden: bool,
}

/// Owner evaluation outcome for a Split preview request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiSplitPreview {
    Incomplete,
    Ready,
    Failed(String),
}

/// Active Split preview state synchronized from the desktop owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSplitPreviewState {
    pub request: GuiSplitRequest,
    pub result: GuiSplitPreview,
}

/// Shell actions for opening, picking, previewing, and committing a Part Modify Split feature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiSplitAction {
    Open,
    OpenEdit(FeatureId),
    Clear,
    SetPickMode(GuiSplitPickMode, SplitMode),
    Preview(Box<GuiSplitRequest>),
    Commit(Box<GuiSplitRequest>),
}

crate::feature_properties::part_dialog_macros::impl_part_action_enabled_commit_gated! {
    GuiSplitAction,
    edits_field: split_edits,
    preview_field: split_preview,
    ready_pat: GuiSplitPreview::Ready,
    avail_field: fillet_available,
    passthrough: [Self::SetPickMode(..)]
}
