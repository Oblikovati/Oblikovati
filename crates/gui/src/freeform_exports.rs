// SPDX-License-Identifier: GPL-2.0-only
//! Public re-exports for Freeform and Spatial Sketch dialog types and actions (#3918).
pub use crate::application::section_view::types::{
    GuiSectionManipulationMode, GuiSectionStage, GuiSectionViewAction, GuiSectionViewMode,
    GuiSectionViewSession, GuiSectionViewState,
};
pub use crate::browser::GuiBrowserProjected2dSketch;
pub use crate::copy_components_dialog::{
    GuiCopyComponentsAction, GuiCopyComponentsRow, GuiCopyComponentsStage, GuiCopyComponentsState,
};
pub use crate::export_objects_dialog::{
    GuiExportObjectCategory, GuiExportObjectItem, GuiExportObjectsAction, GuiExportObjectsSort,
    GuiExportObjectsState,
};
pub use crate::extract_ifeature_dialog::{
    GuiExtractFeatureNode, GuiExtractFeatureParameter, GuiExtractIFeatureAction,
    GuiExtractIFeatureMode, GuiExtractIFeaturePick, GuiExtractIFeatureSaveRequest,
    GuiExtractIFeatureState, GuiExtractPositionGeometry, GuiExtractSizeParameter,
};
pub use crate::freeform_add_distance_dialog::{
    GuiFreeformAddDistanceAction, GuiFreeformAddDistancePick, GuiFreeformAddDistancePickTarget,
    GuiFreeformAddDistancePreview, GuiFreeformAddDistancePreviewState,
    GuiFreeformAddDistanceRequest, GuiFreeformDistanceAnnotation, GuiFreeformEntityFilter,
};
pub use crate::freeform_align_dialog::{
    GuiFreeformAlignAction, GuiFreeformAlignMode, GuiFreeformAlignSelector, GuiFreeformAlignState,
};
pub use crate::freeform_box_dialog::{
    GuiFreeformAction, GuiFreeformBoxAction, GuiFreeformBoxPick, GuiFreeformBoxPickTarget,
    GuiFreeformBoxPreview, GuiFreeformBoxPreviewState, GuiFreeformBoxRequest,
};
pub use crate::freeform_bridge_dialog::{
    GuiFreeformBridgeAction, GuiFreeformBridgeSide, GuiFreeformBridgeState,
};
pub use crate::freeform_convert_dialog::{
    GuiFreeformConvertAction, GuiFreeformConvertPick, GuiFreeformConvertPreview,
    GuiFreeformConvertPreviewState, GuiFreeformConvertRequest, GuiFreeformConvertSpacing,
};
pub use crate::freeform_crease_dialog::{GuiFreeformCreaseMode, GuiFreeformCreaseState};
pub use crate::freeform_cylinder_dialog::{
    GuiFreeformCylinderAction, GuiFreeformCylinderPick, GuiFreeformCylinderPickTarget,
    GuiFreeformCylinderPreview, GuiFreeformCylinderPreviewState, GuiFreeformCylinderRequest,
};
pub use crate::freeform_edit_form_dialog::{
    GuiFreeformEditFormAction, GuiFreeformEditFormFilter, GuiFreeformEditFormSoftFalloff,
    GuiFreeformEditFormSoftType, GuiFreeformEditFormSpace, GuiFreeformEditFormState,
    GuiFreeformEditFormTransformMode,
};
pub use crate::freeform_face_dialog::{
    GuiFreeformFaceAction, GuiFreeformFaceMode, GuiFreeformFaceSides,
};
pub use crate::freeform_flatten_dialog::{
    GuiFreeformFlattenAction, GuiFreeformFlattenMode, GuiFreeformFlattenPickTarget,
    GuiFreeformFlattenState, MIN_FLATTEN_VERTICES,
};
pub use crate::freeform_insert_edge_dialog::{
    GuiFreeformInsertEdgeAction, GuiFreeformInsertEdgeMode, GuiFreeformInsertEdgePick,
    GuiFreeformInsertEdgePreview, GuiFreeformInsertEdgePreviewState, GuiFreeformInsertEdgeRequest,
    GuiFreeformInsertEdgeSelection, GuiFreeformInsertEdgeSide,
};
pub use crate::freeform_make_uniform_dialog::{
    GuiFreeformMakeUniformAction, GuiFreeformMakeUniformState,
};
pub use crate::freeform_match_edge_dialog::types::{
    GuiFreeformMatchEdgeAction, GuiFreeformMatchEdgeContinuity, GuiFreeformMatchEdgePickTarget,
    GuiFreeformMatchEdgeState,
};
pub use crate::freeform_merge_edges_dialog::{GuiFreeformMergeMode, GuiFreeformMergeSet};
pub use crate::freeform_mirror_dialog::{
    GuiFreeformMirrorAction, GuiFreeformMirrorPick, GuiFreeformMirrorPreview,
    GuiFreeformMirrorPreviewState, GuiFreeformMirrorRequest, GuiFreeformMirrorTarget,
};
pub use crate::freeform_plane_dialog::{
    GuiFreeformPlaneAction, GuiFreeformPlanePick, GuiFreeformPlanePickTarget,
    GuiFreeformPlanePreview, GuiFreeformPlanePreviewState, GuiFreeformPlaneRequest,
};
pub use crate::freeform_quadball_dialog::{
    GuiFreeformQuadballAction, GuiFreeformQuadballPick, GuiFreeformQuadballPickTarget,
    GuiFreeformQuadballPreview, GuiFreeformQuadballPreviewState, GuiFreeformQuadballRequest,
};
pub use crate::freeform_sphere_dialog::{
    GuiFreeformSphereAction, GuiFreeformSpherePick, GuiFreeformSpherePickTarget,
    GuiFreeformSpherePreview, GuiFreeformSpherePreviewState, GuiFreeformSphereRequest,
};
pub use crate::freeform_subdivide_dialog::{
    GuiFreeformSubdivideAction, GuiFreeformSubdivideMode, GuiFreeformSubdividePick,
    GuiFreeformSubdividePreview, GuiFreeformSubdividePreviewState, GuiFreeformSubdivideRequest,
};
pub use crate::freeform_symmetry_dialog::{
    GuiFreeformBoxSide, GuiFreeformSymmetryFace, GuiFreeformSymmetryPick, GuiFreeformSymmetryTarget,
};
pub use crate::freeform_thicken_dialog::{
    GuiFreeformThickenAction, GuiFreeformThickenDirectionMode, GuiFreeformThickenPick,
    GuiFreeformThickenPickTarget, GuiFreeformThickenPreview, GuiFreeformThickenPreviewState,
    GuiFreeformThickenRequest,
};
pub use crate::freeform_torus_dialog::{
    GuiFreeformTorusAction, GuiFreeformTorusPick, GuiFreeformTorusPreview,
    GuiFreeformTorusPreviewState, GuiFreeformTorusRequest,
};
pub use crate::freeform_weld_vertices_dialog::{GuiFreeformWeldMode, GuiFreeformWeldState};
pub use crate::helical_curve_dialog::equation_curve_ui::GuiSpatialEquationCurveState;
pub use crate::helical_curve_dialog::helix_ui::{
    GuiHelicalCurveTableRow, GuiHelixEndCondition, GuiSpatialHelixState,
};
pub use crate::helical_curve_dialog::line_types::{
    GuiConstraintVisibilityFilters, GuiConstraintVisibilityState, GuiSpatialArcMode,
    GuiSpatialCandidate, GuiSpatialCandidateKind, GuiSpatialCurveOnFaceState,
    GuiSpatialDimensionAnnotation, GuiSpatialDimensionEditorState, GuiSpatialDimensionState,
    GuiSpatialIncludeGeometryState, GuiSpatialIntersectionSelector, GuiSpatialIntersectionState,
    GuiSpatialLastCommand, GuiSpatialLineState, GuiSpatialMirrorPickMode, GuiSpatialMirrorState,
    GuiSpatialPlanarSelectionKind, GuiSpatialPointState, GuiSpatialProjectOutputMode,
    GuiSpatialProjectPickMode, GuiSpatialProjectToSurfaceState, GuiSpatialSplineState,
};
pub use crate::helical_curve_dialog::silhouette_types::{
    GuiSpatialSilhouettePickMode, GuiSpatialSilhouetteState,
};
pub use crate::helical_curve_dialog::transform_types::{
    GuiSpatialTransformInlineInput, GuiSpatialTransformMode, GuiSpatialTransformPickMode,
    GuiSpatialTransformSpace, GuiSpatialTransformState,
};
pub use crate::helical_curve_dialog::types::{
    GuiHelicalCurveDefinition, GuiHelicalCurveEditSeed, GuiHelicalCurvePreview,
    GuiHelicalCurvePreviewState, GuiHelicalCurveRequest, GuiHelicalCurveViewportPick,
    GuiSpatialConstraintFilter, GuiSpatialSketchAction,
};
pub use crate::sketch::project_to_3d::{
    GuiProjectTo3dTarget, GuiSketchProjectTo3dStatus, PROJECT_TO_3D_DIALOG_TITLE,
};
pub use crate::work_point::{
    GuiGroundedPointState, GuiWorkPointAction, GuiWorkPointMarker, GuiWorkPointMode,
    GuiWorkPointState,
};
