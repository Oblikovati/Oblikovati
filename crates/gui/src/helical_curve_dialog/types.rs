// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI types and actions for 3D Sketch and Helical Curve authoring (#3918).
use super::line_types::{
    GuiSpatialIntersectionSelector, GuiSpatialMirrorPickMode, GuiSpatialProjectOutputMode,
    GuiSpatialProjectPickMode,
};
use super::transform_types::{GuiSpatialTransformMode, GuiSpatialTransformSpace};
use crate::{GuiAuthoringContext, GuiCommandState, GuiOriginPlaneKind};
use oblikovati_model::{document_sketch::DocumentSketchId, sketch::SketchEntityId};

/// Helical Curve definition mode in the Helical Shape tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiHelicalCurveDefinition {
    #[default]
    PitchAndRevolution,
    RevolutionAndHeight,
    PitchAndHeight,
    Spiral,
}

impl GuiHelicalCurveDefinition {
    pub const ALL: [Self; 4] = [
        Self::PitchAndRevolution,
        Self::RevolutionAndHeight,
        Self::PitchAndHeight,
        Self::Spiral,
    ];

    /// Human-readable label shown in the Definition dropdown.
    pub fn label(self) -> &'static str {
        match self {
            Self::PitchAndRevolution => "Pitch and Revolution",
            Self::RevolutionAndHeight => "Revolution and Height",
            Self::PitchAndHeight => "Pitch and Height",
            Self::Spiral => "Spiral",
        }
    }
}

/// Authored Helical Curve values hydrated when editing an existing 3D helix.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiHelicalCurveEditSeed {
    pub sketch: DocumentSketchId,
    pub helix: SketchEntityId,
    pub axis_start: [f64; 3],
    pub axis_end: [f64; 3],
    pub start_point: [f64; 3],
    pub diameter: String,
    pub pitch: String,
    pub revolutions: String,
    pub taper: String,
}

/// Exact draft submitted by the Helical Curve dialog for preview or acceptance.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiHelicalCurveRequest {
    pub document: u64,
    pub sketch: DocumentSketchId,
    pub edit_helix: Option<SketchEntityId>,
    pub axis_start: [f64; 3],
    pub axis_end: [f64; 3],
    pub start_point: [f64; 3],
    pub definition: GuiHelicalCurveDefinition,
    pub diameter: String,
    pub height: String,
    pub pitch: String,
    pub revolutions: String,
    pub taper: String,
}

/// Validation result returned by DesktopOwner for the active Helical Curve draft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiHelicalCurvePreview {
    PendingPicks,
    Ready,
    Failed(String),
}

/// Current Helical Curve preview request paired with its owner status.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiHelicalCurvePreviewState {
    pub request: GuiHelicalCurveRequest,
    pub result: GuiHelicalCurvePreview,
}

/// One 3D viewport click delivered to the active Helical Curve dialog.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiHelicalCurveViewportPick {
    pub sequence: u64,
    pub document: u64,
    pub point: [f64; 3],
}

/// Actions emitted by 3D Sketch controls and the Helical Curve dialog.
/// Available constraint-type filter checkboxes in the 3D Sketch Constraint Visibility dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GuiSpatialConstraintFilter {
    Perpendicular,
    Tangent,
    Coincident,
    Collinear,
    Parallel,
    SmoothG2,
    Equal,
    Symmetric,
    Fix,
    Reference,
}

#[derive(Clone, Debug, PartialEq)]
pub enum GuiSpatialSketchAction {
    Start,
    Edit(DocumentSketchId),
    Finish,
    StartLine,
    CancelLine,
    RepeatLine,
    StartPoint,
    RepeatPoint,
    ToggleCenterPointMode,
    StartArcThreePoint,
    StartArcCenterPoint,
    RepeatArcThreePoint,
    RepeatArcCenterPoint,
    StartSpline,
    StartInterpolationSpline,
    RepeatControlVertexSpline,
    CompleteSpline,
    StartInsertAcad,
    CancelInsertAcad,
    ConvertSelectedSpline,
    InsertSplineVertex,
    StartBend,
    CloseBend,
    ToggleBendEqual(bool),
    SetBendRadiusText(String),
    StartTrim,
    StartExtend,
    StartSplit,
    StartTransform,
    RepeatTransform,
    SetTransformMode(GuiSpatialTransformMode),
    SetTransformSpace(GuiSpatialTransformSpace),
    StartTransformLocate,
    StartTransformOrient,
    PickTransformOriginAxis(oblikovati_model::feature::work_axis::WorkAxisReference),
    CancelTransform,
    StartMirror,
    RepeatMirror,
    SetMirrorPickMode(GuiSpatialMirrorPickMode),
    PickMirrorOriginPlane(GuiOriginPlaneKind),
    ApplyMirror,
    CloseMirror,
    StartCoincident,
    StartColinear,
    StartDimension,
    ToggleDrivenDimension,
    SetDimensionEditorText(String),
    ConfirmDimensionEditor,
    CloseDimensionEditor,
    OpenDimensionEditor(SketchEntityId),
    StartEqual,
    StartEqualFromSearch,
    StartFix,
    StartParallel,
    StartParallelAxis(oblikovati_model::spatial_sketch::SpatialAxis),
    StartPerpendicular,
    StartPerpendicularFromSearch,
    StartTangent,
    StartSmooth,
    StartOnFace,
    StartCurveOnFace,
    StartIncludeGeometry,
    RepeatIncludeGeometry,
    BreakIncludedCurveLink {
        sketch: DocumentSketchId,
        curve: SketchEntityId,
    },
    OpenIncludedCurveProperties {
        sketch: DocumentSketchId,
        curve: SketchEntityId,
    },
    StartIntersectionCurve,
    SetIntersectionSelector(GuiSpatialIntersectionSelector),
    PickIntersectionOriginPlane(GuiOriginPlaneKind),
    ConfirmIntersectionCurve,
    CancelIntersectionCurve,
    EditIntersectionCurveError,
    CancelIntersectionCurveError,
    StartProjectToSurface,
    OpenEditProjectToSurface {
        sketch: DocumentSketchId,
        feature: SketchEntityId,
    },
    SetProjectToSurfacePickMode(GuiSpatialProjectPickMode),
    SetProjectToSurfaceOutputMode(GuiSpatialProjectOutputMode),
    PickProjectToSurfaceDirection(oblikovati_model::feature::work_axis::WorkAxisReference),
    AcceptProjectToSurface,
    ApplyProjectToSurface,
    CancelProjectToSurface,
    StartEquationCurve,
    EditSelectedEquationCurve,
    SetEquationCurveCoordinateSystem(
        oblikovati_model::spatial_sketch::SpatialEquationCoordinateSystem,
    ),
    SetEquationCurveExpr {
        index: u8,
        text: String,
    },
    SetEquationCurveRange {
        is_max: bool,
        text: String,
    },
    SetEquationCurveFieldFocused(bool),
    ToggleEquationCurvePin,
    ToggleEquationCurveAutoFade,
    AcceptEquationCurve,
    CancelEquationCurve,
    ToggleSelectedEquationCurveCurvature,
    StartShowConstraints,
    OpenConstraintVisibilityDialog,
    ToggleConstraintVisibilityFilter(GuiSpatialConstraintFilter),
    ConstraintVisibilitySelectAll,
    ConstraintVisibilityClearAll,
    ApplyConstraintVisibility,
    AcceptConstraintVisibility,
    CancelConstraintVisibility,
    ApplyFixToSelected,
    RemoveFixFromSelected,
    DeleteSelectedEntity,
    DeleteSelectedConstraints,
    ToggleConstruction,
    ToggleSelectedArcConstruction,
    ToggleSelectedArcCurvature,
    ToggleSelectedSplineCurvature,
    ToggleSelectedSplinePolygonVisibility,
    ActivateSplineHandle,
    ToggleSelectedPointCenterPoint,
    OpenSelectOther,
    ToggleOrthoMode,
    CyclePlaneGuide,
    ToggleDynamicInput(bool),
    ToggleSnapObject(bool),
    ToggleInferConstraints(bool),
    ToggleShowConstraints(bool),
    SelectCandidate(usize),
    OpenCandidatesAt([f64; 3]),
    CloseCandidateList,
    DismissCoincidentError,
    DismissCurveOnFaceError,
    InsertCurveOnFacePoint {
        sketch: DocumentSketchId,
        curve: SketchEntityId,
    },
    ToggleCurveOnFaceClosed {
        sketch: DocumentSketchId,
        curve: SketchEntityId,
    },
    BreakCurveOnFaceLink {
        sketch: DocumentSketchId,
        curve: SketchEntityId,
    },
    DeleteCurveOnFace {
        sketch: DocumentSketchId,
        curve: SketchEntityId,
    },
    OpenSilhouetteCurve,
    EditSilhouetteCurve {
        sketch: DocumentSketchId,
        curve: SketchEntityId,
    },
    SetSilhouettePickMode(super::silhouette_types::GuiSpatialSilhouettePickMode),
    PickSilhouetteOriginAxis(oblikovati_model::feature::work_axis::WorkAxisReference),
    ToggleSilhouetteExcludeStraight,
    ToggleSilhouetteExcludeInternal,
    CommitSilhouetteCurve {
        keep_open: bool,
    },
    CancelSilhouetteCurve,
    EditSilhouetteAfterError,
    HideSelectedConstraint,
    ClearSelection,
    OpenHelicalCurve,
    OpenInsertPoints,
    ImportPoints {
        path: String,
        mode: oblikovati_model::spatial_sketch::SpatialPointImportMode,
    },
    OpenEditHelicalCurve {
        sketch: DocumentSketchId,
        helix: SketchEntityId,
    },
    SetHelicalCurveDefinition(GuiHelicalCurveDefinition),
    SetHelicalCurveTableCellEditing(bool),
    ToggleSelectedHelixCurvature,
    PreviewHelicalCurve(Box<GuiHelicalCurveRequest>),
    ClearHelicalCurve,
    CommitHelicalCurve(Box<GuiHelicalCurveRequest>),
    ApplyHelicalCurve(Box<GuiHelicalCurveRequest>),
}

impl GuiSpatialSketchAction {
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        let can_part = state.document.is_some()
            && state.authoring == GuiAuthoringContext::Part
            && !state.transaction_open;
        let in_spatial = can_part && state.active_spatial_sketch.is_some();
        match self {
            Self::Start => can_part,
            Self::Edit(_) => can_part && state.active_spatial_sketch.is_none(),
            Self::Finish
            | Self::StartLine
            | Self::CancelLine
            | Self::RepeatLine
            | Self::StartPoint
            | Self::RepeatPoint
            | Self::ToggleCenterPointMode
            | Self::StartArcThreePoint
            | Self::StartArcCenterPoint
            | Self::RepeatArcThreePoint
            | Self::RepeatArcCenterPoint
            | Self::StartSpline
            | Self::StartInterpolationSpline
            | Self::RepeatControlVertexSpline
            | Self::CompleteSpline
            | Self::ConvertSelectedSpline
            | Self::InsertSplineVertex
            | Self::StartBend
            | Self::CloseBend
            | Self::ToggleBendEqual(_)
            | Self::SetBendRadiusText(_)
            | Self::StartTrim
            | Self::StartExtend
            | Self::StartSplit
            | Self::StartTransform
            | Self::RepeatTransform
            | Self::SetTransformMode(_)
            | Self::SetTransformSpace(_)
            | Self::StartTransformLocate
            | Self::StartTransformOrient
            | Self::PickTransformOriginAxis(_)
            | Self::CancelTransform
            | Self::StartMirror
            | Self::RepeatMirror
            | Self::SetMirrorPickMode(_)
            | Self::PickMirrorOriginPlane(_)
            | Self::ApplyMirror
            | Self::CloseMirror
            | Self::StartCoincident
            | Self::StartColinear
            | Self::StartDimension
            | Self::ToggleDrivenDimension
            | Self::SetDimensionEditorText(_)
            | Self::ConfirmDimensionEditor
            | Self::CloseDimensionEditor
            | Self::OpenDimensionEditor(_)
            | Self::StartEqual
            | Self::StartEqualFromSearch
            | Self::StartFix
            | Self::StartParallel
            | Self::StartParallelAxis(_)
            | Self::StartPerpendicular
            | Self::StartPerpendicularFromSearch
            | Self::StartTangent
            | Self::StartSmooth
            | Self::StartOnFace
            | Self::StartCurveOnFace
            | Self::StartIncludeGeometry
            | Self::RepeatIncludeGeometry
            | Self::BreakIncludedCurveLink { .. }
            | Self::OpenIncludedCurveProperties { .. }
            | Self::StartIntersectionCurve
            | Self::SetIntersectionSelector(_)
            | Self::PickIntersectionOriginPlane(_)
            | Self::ConfirmIntersectionCurve
            | Self::CancelIntersectionCurve
            | Self::EditIntersectionCurveError
            | Self::CancelIntersectionCurveError
            | Self::StartProjectToSurface
            | Self::OpenEditProjectToSurface { .. }
            | Self::SetProjectToSurfacePickMode(_)
            | Self::SetProjectToSurfaceOutputMode(_)
            | Self::PickProjectToSurfaceDirection(_)
            | Self::AcceptProjectToSurface
            | Self::ApplyProjectToSurface
            | Self::CancelProjectToSurface
            | Self::StartEquationCurve
            | Self::EditSelectedEquationCurve
            | Self::SetEquationCurveCoordinateSystem(_)
            | Self::SetEquationCurveExpr { .. }
            | Self::SetEquationCurveRange { .. }
            | Self::SetEquationCurveFieldFocused(_)
            | Self::ToggleEquationCurvePin
            | Self::ToggleEquationCurveAutoFade
            | Self::AcceptEquationCurve
            | Self::CancelEquationCurve
            | Self::ToggleSelectedEquationCurveCurvature
            | Self::StartShowConstraints
            | Self::OpenConstraintVisibilityDialog
            | Self::ToggleConstraintVisibilityFilter(_)
            | Self::ConstraintVisibilitySelectAll
            | Self::ConstraintVisibilityClearAll
            | Self::ApplyConstraintVisibility
            | Self::AcceptConstraintVisibility
            | Self::CancelConstraintVisibility
            | Self::ApplyFixToSelected
            | Self::RemoveFixFromSelected
            | Self::DeleteSelectedEntity
            | Self::DeleteSelectedConstraints
            | Self::ToggleConstruction
            | Self::ToggleSelectedArcConstruction
            | Self::ToggleSelectedArcCurvature
            | Self::ToggleSelectedSplineCurvature
            | Self::ToggleSelectedSplinePolygonVisibility
            | Self::ActivateSplineHandle
            | Self::ToggleSelectedPointCenterPoint
            | Self::OpenSelectOther
            | Self::ToggleOrthoMode
            | Self::CyclePlaneGuide
            | Self::ToggleDynamicInput(_)
            | Self::ToggleSnapObject(_)
            | Self::ToggleInferConstraints(_)
            | Self::ToggleShowConstraints(_)
            | Self::SelectCandidate(_)
            | Self::OpenCandidatesAt(_)
            | Self::CloseCandidateList
            | Self::DismissCoincidentError
            | Self::DismissCurveOnFaceError
            | Self::InsertCurveOnFacePoint { .. }
            | Self::ToggleCurveOnFaceClosed { .. }
            | Self::BreakCurveOnFaceLink { .. }
            | Self::DeleteCurveOnFace { .. }
            | Self::OpenSilhouetteCurve
            | Self::EditSilhouetteCurve { .. }
            | Self::SetSilhouettePickMode(_)
            | Self::PickSilhouetteOriginAxis(_)
            | Self::ToggleSilhouetteExcludeStraight
            | Self::ToggleSilhouetteExcludeInternal
            | Self::CommitSilhouetteCurve { .. }
            | Self::CancelSilhouetteCurve
            | Self::EditSilhouetteAfterError
            | Self::HideSelectedConstraint
            | Self::ClearSelection
            | Self::OpenHelicalCurve
            | Self::OpenInsertPoints
            | Self::ImportPoints { .. }
            | Self::StartInsertAcad
            | Self::CancelInsertAcad
            | Self::SetHelicalCurveDefinition(_)
            | Self::SetHelicalCurveTableCellEditing(_)
            | Self::ToggleSelectedHelixCurvature => in_spatial,
            Self::OpenEditHelicalCurve { sketch, helix } => {
                can_part
                    && state.active_spatial_sketch == Some(*sketch)
                    && state
                        .browser
                        .as_ref()
                        .is_some_and(|b| b.helical_curve_edits.contains_key(&(sketch.0, helix.0)))
            }
            Self::PreviewHelicalCurve(req) => {
                can_part
                    && state.document == Some(req.document)
                    && state.active_spatial_sketch == Some(req.sketch)
            }
            Self::ClearHelicalCurve => true,
            Self::CommitHelicalCurve(req) | Self::ApplyHelicalCurve(req) => {
                can_part
                    && state.document == Some(req.document)
                    && state.active_spatial_sketch == Some(req.sketch)
                    && state.helical_curve_preview.as_ref().is_some_and(|preview| {
                        preview.request == **req && preview.result == GuiHelicalCurvePreview::Ready
                    })
            }
        }
    }
}
