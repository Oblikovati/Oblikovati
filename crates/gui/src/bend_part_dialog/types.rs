// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI action, pick, preview, and edit-seed types for Part Modify Bend Part (#3918).
use crate::declarative::view_models::feature::{BendDirection, BendMethod, BendSide};
use crate::{GuiAuthoringContext, GuiCommandState};
use oblikovati_foundation::{
    DatumFeatureId as FeatureId, DocumentSketchId, SketchLocalEntityId as SketchEntityId,
};

/// Active viewport selection mode for the Bend Part Properties panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiBendPartPickMode {
    #[default]
    BendLine,
    Solid,
}

/// Geometry payload returned by the desktop owner after a viewport pick for Bend Part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiBendPartPickKind {
    BendLine {
        sketch: DocumentSketchId,
        line_entity: SketchEntityId,
        default_body: Option<Vec<u8>>,
    },
    Solid(Vec<u8>),
}

/// One viewport pick result for Bend Part scoped to a document generation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiBendPartPick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub kind: GuiBendPartPickKind,
}

/// Authored values used to hydrate the Bend Part Properties panel when editing an existing feature.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiBendPartEditSeed {
    pub body: Vec<u8>,
    pub sketch: DocumentSketchId,
    pub line_entity: SketchEntityId,
    pub method: BendMethod,
    pub radius_cm: f64,
    pub angle_rad: f64,
    pub arc_length_cm: f64,
    pub side: BendSide,
    pub direction: BendDirection,
    pub bend_minimum: bool,
}

/// Typed preview/commit request emitted by the Bend Part Properties panel.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiBendPartRequest {
    pub document: u64,
    pub generation: u64,
    pub feature: Option<FeatureId>,
    pub body: Option<Vec<u8>>,
    pub sketch: Option<DocumentSketchId>,
    pub line_entity: Option<SketchEntityId>,
    pub method: BendMethod,
    pub radius_cm: f64,
    pub angle_rad: f64,
    pub arc_length_cm: f64,
    pub side: BendSide,
    pub direction: BendDirection,
    pub bend_minimum: bool,
    pub preview_hidden: bool,
}

/// Preview evaluation status reported by the desktop owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiBendPartPreview {
    Ready,
    Incomplete,
    Failed(String),
}

/// Current preview state paired with the request it evaluated.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiBendPartPreviewState {
    pub request: GuiBendPartRequest,
    pub result: GuiBendPartPreview,
}

/// Actions dispatched between the Bend Part GUI panel and the desktop owner.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiBendPartAction {
    Open,
    OpenEdit(FeatureId),
    SetPickMode(GuiBendPartPickMode),
    Clear,
    Preview(Box<GuiBendPartRequest>),
    Commit(Box<GuiBendPartRequest>),
}

impl GuiBendPartAction {
    /// True when the action is valid in the active desktop command state.
    pub fn enabled(&self, state: &GuiCommandState) -> bool {
        if state.document.is_none() || state.transaction_open {
            return false;
        }
        state.authoring == GuiAuthoringContext::Part
    }
}
