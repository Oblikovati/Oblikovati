// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI state and shell action types for Shape Generator (#3918).
use crate::declarative::view_models::shape_generator::{
    GuiPreserveRegionShape as PreserveRegionShape, GuiPromoteDestination as PromoteDestination,
    GuiReportOptions as ReportOptions, GuiShapeGeneratorMeshSettings as ShapeGeneratorMeshSettings,
    GuiShapeGeneratorSettings as ShapeGeneratorSettings,
    GuiShapeGeneratorStudy as ShapeGeneratorStudy, GuiStudyConstraintKind as StudyConstraintKind,
    GuiStudyLoadKind as StudyLoadKind, GuiStudyReadiness as StudyReadiness,
    GuiStudyRunOutcome as StudyRunOutcome,
};
use crate::{GuiAuthoringContext, GuiCommandState};

/// Active geometry picking target while a Shape Generator dialog is open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiShapeGeneratorPickMode {
    #[default]
    None,
    SolidFace,
    CylindricalFace,
    StraightEdge,
}

/// Face pick delivered from the viewport to a Shape Generator dialog.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiShapeGeneratorFacePick {
    pub face_ref: String,
    pub label: String,
    pub center: [f64; 3],
    pub normal: [f64; 3],
    pub is_cylindrical: bool,
    pub axis: [f64; 3],
}

/// Straight edge pick delivered from the viewport for load direction.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiShapeGeneratorEdgePick {
    pub edge_ref: String,
    pub label: String,
    pub direction: [f64; 3],
}

/// Live preview/glyph summary mirrored into `GuiCommandState` for verification.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiShapeGeneratorGlyphs {
    pub preserve_preview: Option<PreserveRegionShape>,
    pub symmetry_preview_planes: usize,
    pub symmetry_accepted_planes: usize,
    pub force_arrows: usize,
    pub pressure_arrows: usize,
    pub gravity_arrow: bool,
    pub gravity_reversed: bool,
    pub moment_circular_arrows: usize,
    pub bearing_arrows: usize,
    pub highlighted_face: Option<String>,
    pub mesh_triangles: usize,
    pub result_displayed: bool,
}

/// Host-owned Shape Generator snapshot mirrored into GUI frames.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiShapeGeneratorState {
    pub active: bool,
    pub intro_open: bool,
    pub solid_body_count: usize,
    pub study: ShapeGeneratorStudy,
    pub mesh_visible: bool,
    pub readiness: StudyReadiness,
    pub last_run: Option<StudyRunOutcome>,
    pub notice: Option<String>,
    pub pick_seq: u64,
    pub picked_face: Option<GuiShapeGeneratorFacePick>,
    pub picked_edge: Option<GuiShapeGeneratorEdgePick>,
    pub bbox_center: [f64; 3],
    pub bbox_extent: [f64; 3],
    pub glyphs: GuiShapeGeneratorGlyphs,
}

impl Default for GuiShapeGeneratorState {
    fn default() -> Self {
        let study = ShapeGeneratorStudy::default();
        let readiness = crate::declarative::view_models::shape_generator::default_study_readiness();
        Self {
            active: false,
            intro_open: false,
            solid_body_count: 0,
            study,
            mesh_visible: false,
            readiness,
            last_run: None,
            notice: None,
            pick_seq: 0,
            picked_face: None,
            picked_edge: None,
            bbox_center: [0.0; 3],
            bbox_extent: [4.0, 2.5, 2.0],
            glyphs: GuiShapeGeneratorGlyphs::default(),
        }
    }
}

/// Draft payload for Preserve Region preview/commit.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiPreserveRegionDraft {
    pub name: String,
    pub shape: PreserveRegionShape,
    pub face_ref: String,
    pub center: [f64; 3],
    pub normal: [f64; 3],
    pub radius_mm: f64,
    pub length_mm: f64,
    pub width_mm: f64,
    pub height_mm: f64,
    pub display_glyph: bool,
}

/// Draft payload for Symmetry Plane preview/commit.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSymmetryPlaneDraft {
    pub name: String,
    pub origin: [f64; 3],
    pub active_planes: [bool; 3],
    pub display_glyph: bool,
}

/// Draft payload for a constraint preview/commit.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiConstraintDraft {
    pub edit_id: Option<u64>,
    pub name: String,
    pub kind: StudyConstraintKind,
}

/// Draft payload for a load preview/commit.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiLoadDraft {
    pub edit_id: Option<u64>,
    pub name: String,
    pub kind: StudyLoadKind,
}

/// GUI actions routed between Shape Generator UI and `DesktopOwner`.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiShapeGeneratorAction {
    EnterEnvironment,
    AcknowledgeIntro,
    CancelIntro,
    FinishAnalysis,
    OpenSettings,
    ApplySettings(ShapeGeneratorSettings),
    OpenPreserveRegion,
    PreviewPreserveRegion(Option<GuiPreserveRegionDraft>),
    CommitPreserveRegion(GuiPreserveRegionDraft),
    OpenSymmetryPlane,
    PreviewSymmetryPlane(Option<GuiSymmetryPlaneDraft>),
    CommitSymmetryPlane(GuiSymmetryPlaneDraft),
    ToggleMeshView,
    OpenMeshSettings,
    ApplyMeshSettings(ShapeGeneratorMeshSettings),
    OpenFixedConstraint,
    OpenFrictionlessConstraint,
    OpenPinConstraint,
    PreviewConstraint(Option<GuiConstraintDraft>),
    CommitConstraint(GuiConstraintDraft),
    OpenForce,
    OpenPressure,
    OpenGravity,
    OpenMoment,
    OpenBearingLoad,
    OpenEditLoad(u64),
    PreviewLoad(Option<GuiLoadDraft>),
    CommitLoad(GuiLoadDraft),
    OpenGenerateShape,
    RunGenerateShape,
    OpenPromoteShape,
    CommitPromoteShape {
        destination: PromoteDestination,
        stl_path: String,
    },
    OpenReport,
    GenerateReport(ReportOptions),
    SetPickMode(GuiShapeGeneratorPickMode),
    DismissNotice,
}

impl GuiShapeGeneratorAction {
    /// Returns whether this action is enabled in the current GUI state.
    pub fn enabled(&self, state: &GuiCommandState) -> bool {
        if state.document.is_none() || state.transaction_open {
            return false;
        }
        let is_part = state.document_type == Some(oblikovati_api::types::DOCUMENT_PART);
        if !is_part {
            return false;
        }
        match self {
            Self::EnterEnvironment => {
                matches!(
                    state.authoring,
                    GuiAuthoringContext::Part | GuiAuthoringContext::ShapeGenerator
                )
            }
            Self::AcknowledgeIntro | Self::CancelIntro | Self::DismissNotice => true,
            Self::OpenPromoteShape | Self::OpenReport => {
                state.authoring == GuiAuthoringContext::ShapeGenerator
                    && state
                        .shape_generator
                        .as_ref()
                        .is_some_and(|sg| sg.study.result.is_some())
            }
            _ => state.authoring == GuiAuthoringContext::ShapeGenerator,
        }
    }
}
