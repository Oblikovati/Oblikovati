// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI contract types for the Part Pattern Circular Pattern Properties panel (#3918).
use oblikovati_foundation::DatumFeatureId as FeatureId;
pub use oblikovati_model::feature::circular_pattern::{
    CircularPatternAxisRef as GuiCircularPatternAxisRef,
    CircularPatternComputeMethod as GuiCircularPatternComputeMethod,
    CircularPatternInclusion as GuiCircularPatternInclusion,
    CircularPatternIrregularMember as GuiCircularPatternIrregularMember,
    CircularPatternOrientation as GuiCircularPatternOrientation,
    CircularPatternOriginAxis as GuiCircularPatternOriginAxis,
    CircularPatternPointRef as GuiCircularPatternPointRef,
    CircularPatternSpacing as GuiCircularPatternSpacing,
};

/// Active selection target inside the Circular Pattern Properties panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiCircularPatternPickTarget {
    #[default]
    Features,
    RotationAxis,
    BasePoint,
    IrregularMember(usize),
    Boundary,
    OccurrenceBase,
}

/// One typed entity picked from the Model Browser or 3D viewport for Circular Pattern.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiCircularPatternPickKind {
    Feature(FeatureId),
    Axis {
        axis_ref: GuiCircularPatternAxisRef,
        origin: [f64; 3],
        direction: [f64; 3],
        label: String,
    },
    Point {
        point_ref: GuiCircularPatternPointRef,
        label: String,
    },
    IrregularMember {
        row: usize,
        member_index: u32,
        angle_degrees: f64,
    },
    BoundaryFace {
        face_key: Vec<u8>,
        label: String,
    },
}

/// Generation-scoped pick event delivered from the desktop owner to the Circular Pattern panel.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiCircularPatternPick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub kind: GuiCircularPatternPickKind,
}

/// Saved authored settings of an existing Circular Pattern feature for Edit Feature hydration.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiCircularPatternEditSeed {
    pub sources: Vec<FeatureId>,
    pub count: u32,
    pub angle_degrees: f64,
    pub spacing: GuiCircularPatternSpacing,
    pub axis_ref: Option<GuiCircularPatternAxisRef>,
    pub axis_origin: [f64; 3],
    pub axis_direction: [f64; 3],
    pub axis_label: String,
    pub mid_plane: bool,
    pub orientation: GuiCircularPatternOrientation,
    pub base_point: Option<GuiCircularPatternPointRef>,
    pub base_point_label: String,
    pub irregular_members: Vec<GuiCircularPatternIrregularMember>,
    pub compute_method: GuiCircularPatternComputeMethod,
    pub boundary_face: Option<Vec<u8>>,
    pub boundary_label: String,
    pub offset_mm: f64,
    pub inclusion: GuiCircularPatternInclusion,
    pub occurrence_base: Option<GuiCircularPatternPointRef>,
    pub occurrence_base_label: String,
}

/// Generation-scoped Circular Pattern create/edit draft sent from the Properties panel to the owner.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiCircularPatternRequest {
    pub document: u64,
    pub generation: u64,
    pub feature: Option<FeatureId>,
    pub sources: Vec<FeatureId>,
    pub count: u32,
    pub angle_degrees: f64,
    pub spacing: GuiCircularPatternSpacing,
    pub axis_ref: Option<GuiCircularPatternAxisRef>,
    pub axis_origin: Option<[f64; 3]>,
    pub axis_direction: Option<[f64; 3]>,
    pub mid_plane: bool,
    pub orientation: GuiCircularPatternOrientation,
    pub base_point: Option<GuiCircularPatternPointRef>,
    pub irregular_members: Vec<GuiCircularPatternIrregularMember>,
    pub compute_method: GuiCircularPatternComputeMethod,
    pub boundary_face: Option<Vec<u8>>,
    pub offset_mm: f64,
    pub inclusion: GuiCircularPatternInclusion,
    pub occurrence_base: Option<GuiCircularPatternPointRef>,
    pub preview_hidden: bool,
}

/// Owner evaluation outcome for a Circular Pattern preview request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiCircularPatternPreview {
    Incomplete,
    Ready,
    Failed(String),
}

/// Active Circular Pattern preview state synchronized from the desktop owner.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiCircularPatternPreviewState {
    pub request: GuiCircularPatternRequest,
    pub result: GuiCircularPatternPreview,
}

/// Shell actions for opening, picking, previewing, and committing a Circular Pattern feature.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiCircularPatternAction {
    Open,
    OpenEdit(FeatureId),
    Clear,
    SetPickTarget(GuiCircularPatternPickTarget),
    PickOriginAxis(GuiCircularPatternOriginAxis),
    PickOriginCenter,
    Preview(Box<GuiCircularPatternRequest>),
    Commit(Box<GuiCircularPatternRequest>),
}

crate::feature_properties::part_dialog_macros::impl_part_action_enabled! {
    GuiCircularPatternAction,
    edits_field: circular_pattern_edits,
    preview_field: circular_pattern_preview,
    ready_pat: GuiCircularPatternPreview::Ready,
    avail_field: certified_part_feature_available,
    passthrough: [Self::SetPickTarget(_), Self::PickOriginAxis(_), Self::PickOriginCenter]
}
