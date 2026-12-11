// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI boundary types for the Part Rectangular Pattern Properties panel (#3918).
use crate::declarative::view_models::feature::{
    PatternBoundaryInclusion, PatternCreationMethod, PatternDirectionRef, PatternOrientation,
    PatternPointRef, PatternTargetMode, RectangularDistribution,
};
use crate::{GuiAuthoringContext, GuiCommandState};
use oblikovati_foundation::{DatumFeatureId as FeatureId, WorkAxisReference};

/// Active selection slot inside the Rectangular Pattern Properties panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiPatternSelectionTarget {
    #[default]
    Features,
    DirectionA,
    DirectionB,
    IrregularMember {
        axis: usize,
        row: usize,
    },
    Boundary,
    OccurrenceBase,
}

/// One draft irregular-distance row carried between GUI and DesktopOwner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiPatternIrregularRow {
    pub members: Vec<[i64; 2]>,
    pub distance: String,
}

/// Optional Extents boundary selection carried in a draft request.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiPatternBoundaryDraft {
    pub face: Vec<u8>,
    pub offset: String,
    pub inclusion: PatternBoundaryInclusion,
    pub occurrence_base: Option<PatternPointRef>,
}

/// Generation-scoped Rectangular Pattern draft sent from GUI to DesktopOwner.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiRectangularPatternRequest {
    pub document: u64,
    pub generation: u64,
    pub feature: Option<FeatureId>,
    pub mode: PatternTargetMode,
    pub sources: Vec<FeatureId>,
    pub direction_axes: [Option<PatternDirectionRef>; 2],
    pub direction_reversed: [bool; 2],
    pub counts: [String; 2],
    pub distances: [String; 2],
    pub distribution: [RectangularDistribution; 2],
    pub mid_plane: [bool; 2],
    pub irregular: [Vec<GuiPatternIrregularRow>; 2],
    pub creation_method: PatternCreationMethod,
    pub orientation: PatternOrientation,
    pub boundary: Option<GuiPatternBoundaryDraft>,
    pub preview_hidden: bool,
}

/// Edit seed hydrated from an existing persisted Rectangular Pattern feature.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiRectangularPatternEditSeed {
    pub mode: PatternTargetMode,
    pub sources: Vec<FeatureId>,
    pub direction_axes: [Option<PatternDirectionRef>; 2],
    pub direction_reversed: [bool; 2],
    pub counts: [String; 2],
    pub distances: [String; 2],
    pub distribution: [RectangularDistribution; 2],
    pub mid_plane: [bool; 2],
    pub irregular: [Vec<GuiPatternIrregularRow>; 2],
    pub creation_method: PatternCreationMethod,
    pub orientation: PatternOrientation,
    pub boundary: Option<GuiPatternBoundaryDraft>,
}

/// One pick forwarded from the Model Browser or 3D viewport into the Rectangular Pattern panel.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiRectangularPatternPickPayload {
    Feature(FeatureId),
    Direction(PatternDirectionRef),
    IrregularMember([i64; 2]),
    BoundaryFace(Vec<u8>),
    OccurrenceBase(PatternPointRef),
}

/// Sequence-numbered pick event published by DesktopOwner for the active Rectangular Pattern draft.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiRectangularPatternPick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub target: GuiPatternSelectionTarget,
    pub payload: GuiRectangularPatternPickPayload,
}

/// Direction indicator arrow projected to screen coordinates or model coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuiPatternDirectionIndicator {
    pub start: [f64; 3],
    pub end: [f64; 3],
}

/// Evaluation status for the current Rectangular Pattern draft.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiRectangularPatternPreview {
    Incomplete,
    Ready {
        occurrence_count: usize,
        directions: [Option<GuiPatternDirectionIndicator>; 2],
    },
    Failed(String),
}

/// Current preview state paired with the exact draft that produced it.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiRectangularPatternPreviewState {
    pub request: GuiRectangularPatternRequest,
    pub result: GuiRectangularPatternPreview,
}

/// Actions dispatched between GUI, Ribbon, Model Browser, and DesktopOwner.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiRectangularPatternAction {
    Open,
    OpenEdit(FeatureId),
    SetSelectionTarget(GuiPatternSelectionTarget),
    PickOriginAxis(WorkAxisReference),
    PickOriginCenter,
    Preview(Box<GuiRectangularPatternRequest>),
    Commit(Box<GuiRectangularPatternRequest>),
    Clear,
}

impl GuiRectangularPatternAction {
    /// Enable Rectangular Pattern when a Part with at least one feature is active.
    pub fn enabled(&self, state: &GuiCommandState) -> bool {
        if matches!(self, Self::Clear) {
            return true;
        }
        if state.authoring != GuiAuthoringContext::Part
            || state.transaction_open
            || state.document.is_none()
        {
            return false;
        }
        match self {
            Self::Open => state
                .browser
                .as_ref()
                .is_some_and(|browser| !browser.features.is_empty()),
            Self::OpenEdit(id) => state
                .browser
                .as_ref()
                .is_some_and(|browser| browser.part_rectangular_pattern_edits.contains_key(id)),
            Self::SetSelectionTarget(_) | Self::PickOriginAxis(_) | Self::PickOriginCenter => true,
            Self::Preview(req) | Self::Commit(req) => {
                state.document == Some(req.document)
                    && state.document_generation == Some(req.generation)
                    && state.certified_part_feature_available
            }
            Self::Clear => true,
        }
    }
}
