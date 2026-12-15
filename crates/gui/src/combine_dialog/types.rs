// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI contract types for the Part Modify Combine Properties panel (#3918).
use crate::declarative::view_models::feature::CombineOperation;
use oblikovati_foundation::DatumFeatureId as FeatureId;

/// Active solid selector in the Combine Properties panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiCombinePickMode {
    #[default]
    Base,
    Toolbodies,
}

/// Saved authored settings of an existing Combine feature for browser Edit Feature hydration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiCombineEditSeed {
    pub base_body: Vec<u8>,
    pub tool_bodies: Vec<Vec<u8>>,
    pub operation: CombineOperation,
    pub keep_toolbodies: bool,
}

/// Generation-scoped viewport solid pick resolved by the desktop owner for Combine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiCombinePick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub body: Vec<u8>,
}

/// Generation-scoped Combine create/edit draft sent from the Properties panel to the owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiCombineRequest {
    pub document: u64,
    pub generation: u64,
    pub feature: Option<FeatureId>,
    pub base_body: Option<Vec<u8>>,
    pub tool_bodies: Vec<Vec<u8>>,
    pub operation: CombineOperation,
    pub keep_toolbodies: bool,
    pub preview_hidden: bool,
}

/// Owner evaluation outcome for a Combine preview request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiCombinePreview {
    Incomplete,
    Ready,
    Failed(String),
}

/// Active Combine preview state synchronized from the desktop owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiCombinePreviewState {
    pub request: GuiCombineRequest,
    pub result: GuiCombinePreview,
}

/// Shell actions for opening, picking, previewing, and committing a Part Modify Combine feature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiCombineAction {
    Open,
    OpenEdit(FeatureId),
    Clear,
    SetPickMode(GuiCombinePickMode),
    Preview(Box<GuiCombineRequest>),
    Commit(Box<GuiCombineRequest>),
}

crate::feature_properties::part_dialog_macros::impl_part_action_enabled_commit_gated! {
    GuiCombineAction,
    edits_field: combine_edits,
    preview_field: combine_preview,
    ready_pat: GuiCombinePreview::Ready,
    avail_field: fillet_available,
    passthrough: [Self::SetPickMode(_)]
}
