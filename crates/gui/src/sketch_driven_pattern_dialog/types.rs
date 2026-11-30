// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI contract types for the Part Pattern Sketch Driven Pattern Properties panel (#3918).
use crate::{GuiAuthoringContext, GuiCommandState};
pub use oblikovati_model::feature::sketch_driven_pattern::{
    SketchDrivenPatternBasePoint as GuiSketchDrivenPatternBasePoint,
    SketchDrivenPatternComputeMethod as GuiSketchDrivenPatternComputeMethod,
    SketchDrivenPatternOrientation as GuiSketchDrivenPatternOrientation,
};
use oblikovati_model::{
    document_sketch::DocumentSketchId, feature::FeatureId, sketch::SketchEntityId,
};

/// Active selection target inside the Sketch Driven Pattern Properties panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSketchDrivenPatternPickTarget {
    #[default]
    Features,
    SketchPoints,
    BasePoint,
    ReferenceFace,
    Solids,
}

/// Auto-detected completed point sketch exposed on the browser state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSketchDrivenPatternAutoPoints {
    pub sketch: DocumentSketchId,
    pub points: Vec<SketchEntityId>,
}

/// One typed entity picked from the Model Browser or 3D viewport for Sketch Driven Pattern.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiSketchDrivenPatternPickKind {
    Feature {
        id: FeatureId,
        target_body: Option<Vec<u8>>,
        target_body_label: Option<String>,
    },
    SketchPoints {
        sketch: DocumentSketchId,
        points: Vec<SketchEntityId>,
    },
    BasePoint {
        point: GuiSketchDrivenPatternBasePoint,
        label: String,
    },
    ReferenceFace {
        face: Vec<u8>,
        label: String,
    },
    Solid {
        body: Vec<u8>,
        label: String,
    },
}

/// Generation-scoped pick event delivered from the desktop owner to the panel.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSketchDrivenPatternPick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub kind: GuiSketchDrivenPatternPickKind,
}

/// Saved authored settings of an existing Sketch Driven Pattern for Edit Feature hydration.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSketchDrivenPatternEditSeed {
    pub sources: Vec<FeatureId>,
    pub point_sketch: DocumentSketchId,
    pub points: Vec<SketchEntityId>,
    pub orientation: GuiSketchDrivenPatternOrientation,
    pub reference_face: Option<Vec<u8>>,
    pub reference_face_label: Option<String>,
    pub base_point: Option<GuiSketchDrivenPatternBasePoint>,
    pub base_point_label: Option<String>,
    pub target_body: Option<Vec<u8>>,
    pub target_body_label: Option<String>,
    pub compute_method: GuiSketchDrivenPatternComputeMethod,
}

/// Generation-scoped create/edit draft sent from the Properties panel to the owner.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSketchDrivenPatternRequest {
    pub document: u64,
    pub generation: u64,
    pub feature: Option<FeatureId>,
    pub sources: Vec<FeatureId>,
    pub point_sketch: Option<DocumentSketchId>,
    pub points: Vec<SketchEntityId>,
    pub orientation: GuiSketchDrivenPatternOrientation,
    pub reference_face: Option<Vec<u8>>,
    pub base_point: Option<GuiSketchDrivenPatternBasePoint>,
    pub target_body: Option<Vec<u8>>,
    pub compute_method: GuiSketchDrivenPatternComputeMethod,
    pub preview_hidden: bool,
}

/// Owner evaluation outcome for a Sketch Driven Pattern preview request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiSketchDrivenPatternPreview {
    Incomplete,
    Ready,
    Failed(String),
}

/// Active Sketch Driven Pattern preview state synchronized from the desktop owner.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSketchDrivenPatternPreviewState {
    pub request: GuiSketchDrivenPatternRequest,
    pub result: GuiSketchDrivenPatternPreview,
}

/// Shell actions for opening, picking, previewing, and committing a Sketch Driven Pattern.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiSketchDrivenPatternAction {
    Open,
    OpenEdit(FeatureId),
    Clear,
    SetPickTarget(GuiSketchDrivenPatternPickTarget),
    Preview(Box<GuiSketchDrivenPatternRequest>),
    Commit(Box<GuiSketchDrivenPatternRequest>),
}

impl GuiSketchDrivenPatternAction {
    /// Whether this Sketch Driven Pattern action is enabled in the current command state.
    pub fn enabled(&self, state: &GuiCommandState) -> bool {
        let part_open = state.document.is_some()
            && state.authoring == GuiAuthoringContext::Part
            && !state.transaction_open;
        match self {
            Self::Open => part_open && state.certified_part_feature_available,
            Self::OpenEdit(feature) => {
                part_open
                    && state.certified_part_feature_available
                    && state
                        .browser
                        .as_ref()
                        .is_some_and(|b| b.sketch_driven_pattern_edits.contains_key(feature))
            }
            Self::Clear | Self::SetPickTarget(_) => true,
            Self::Preview(request) => {
                part_open
                    && state.certified_part_feature_available
                    && state.document == Some(request.document)
                    && state.document_generation == Some(request.generation)
            }
            Self::Commit(request) => {
                part_open
                    && state.certified_part_feature_available
                    && state.document == Some(request.document)
                    && state
                        .sketch_driven_pattern_preview
                        .as_ref()
                        .is_some_and(|preview| {
                            preview.request == **request
                                && preview.result == GuiSketchDrivenPatternPreview::Ready
                        })
            }
        }
    }
}
