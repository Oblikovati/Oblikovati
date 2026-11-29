// SPDX-License-Identifier: GPL-2.0-only
//! Owned Dear ImGui frames for the application viewport draw boundary.
mod accessibility;
#[cfg(target_arch = "wasm32")]
#[allow(unsafe_code)]
mod wasm_c_abi;
pub use accessibility::{
    GuiAccessibleFocus, GuiClosePrompt, GuiClosePromptButton, GuiClosePromptChoice,
};
mod activity;
mod application;
#[cfg(test)]
mod test_context;
pub use application::document_creation::{
    template_previews::GuiTemplateSheet,
    templates::{
        GuiDocumentTemplate, GuiProjectTemplate, GuiTemplateFolder, GuiTemplateKind,
        GuiTemplateMaterial, GuiTemplateMaterialEntry, GuiTemplateUnits,
    },
};
mod appearance_choice;
mod asset_choice;
pub use asset_choice::{GuiAppearancePreview, GuiAssetChoice, GuiAssetLibrary, GuiMaterialData};
mod appearance_editor;
mod asset_browser_view;
mod material_editor;
pub use appearance_editor::{
    AppearanceCopy, AppearanceTemplate, GuiAppearanceChange, GuiAppearanceEdit,
};
pub use material_editor::GuiMaterialEdit;
mod browser;
pub use browser::{
    GuiBrowserBlockInstance, GuiBrowserBody, GuiBrowserCircularPattern, GuiBrowserFeature,
    GuiBrowserKind, GuiBrowserOccurrence, GuiBrowserRectangularPattern, GuiBrowserSketch,
    GuiExtrudeEditSeed, GuiFilletEditSeed, GuiMaterialChoice, GuiModelBrowser, GuiOccurrencePath,
};
mod clipboard;
pub use activity::GuiFrameActivity;
pub use clipboard::GuiClipboard;
mod chrome;
mod color_scheme_state;
mod command_ids;
mod commands;
#[allow(unsafe_code)]
mod context_owner;
mod dockable_lifecycle;
mod dockable_window;
mod document_tabs;
mod document_units;
mod document_units_draft;
mod engine;
mod external_dock_window;
mod files;
mod frame_keys;
mod history_browser;
mod input;
mod material_browser;
mod parameter_drafts;
mod parameter_panel;
mod parameter_snapshot;
pub use parameter_drafts::{
    GuiParameterAck, GuiParameterDrafts, GuiParameterTextEdit, GuiParameterTextField,
    GuiParameterTextTarget,
};
pub use parameter_panel::{
    GuiParameterAction, GuiParameterChoiceEdit, GuiParameterCreation, GuiParameterGroupAction,
    GuiParameterGroupEdit, GuiParameterInitialValue, GuiParameterLinkEdit,
    GuiParameterRowOperation, GuiParameterToggleField, GuiParameterToleranceEdit,
};
pub use parameter_snapshot::{
    GuiParameterEngineering, GuiParameterGroup, GuiParameterLinkParameter, GuiParameterLinkSource,
    GuiParameterRow, GuiParameterSnapshot,
};
mod parameters;
mod ribbon;
mod ribbon_axis_group;
mod ribbon_command_layout;
mod ribbon_fit;
mod ribbon_key_tips;
mod ribbon_panel_contents;
mod ribbon_panels;
mod ribbon_part_assets;
mod ribbon_split;
mod selection_filter;
pub use selection_filter::{GuiSelectionFilter, GuiSelectionFilterEntry, GuiSelectionKind};
mod freeform_add_distance_dialog;
mod freeform_box_dialog;
mod freeform_convert_dialog;
mod freeform_cylinder_dialog;
mod freeform_edit_form_dialog;
mod freeform_exports;
mod freeform_face_dialog;
mod freeform_flatten_dialog;
mod freeform_insert_edge_dialog;
mod freeform_match_edge_dialog;
mod freeform_mirror_dialog;
mod freeform_plane_dialog;
mod freeform_quadball_dialog;
mod freeform_sphere_dialog;
mod freeform_symmetry_dialog;
mod freeform_thicken_dialog;
mod freeform_torus_dialog;
mod work_plane_dialog;
pub use freeform_exports::*;
mod shape_generator;
pub use shape_generator::{
    GuiConstraintDraft, GuiLoadDraft, GuiPreserveRegionDraft, GuiShapeGeneratorAction,
    GuiShapeGeneratorEdgePick, GuiShapeGeneratorFacePick, GuiShapeGeneratorGlyphs,
    GuiShapeGeneratorPickMode, GuiShapeGeneratorState, GuiSymmetryPlaneDraft,
};
pub use work_plane_dialog::types::{
    GuiWorkPlaneAction, GuiWorkPlaneMode, GuiWorkPlanePick, GuiWorkPlaneRequest,
    GuiWorkPlaneViewportPick,
};
mod sketch;
pub use application::document_opening::GuiInspectedFile;
pub use application::document_tabs::windows::{GuiDocumentWindow, active_window_name};
pub use application::home_recent_documents::{GuiRecentAction, GuiRecentDocument};
pub use application::quick_access_toolbar::plane_selection::{GuiOriginPlane, GuiOriginPlaneKind};
pub use application::viewport_orientation::{
    GuiCubeFace, GuiNavigationMode, GuiOrientCommand, GuiOrientationLayout, GuiViewAxes,
    GuiViewCommand, GuiViewProjection, GuiViewStep,
};
pub use application::workspace_layout::body_properties::{GuiAppearanceChoice, GuiBodyPhysical};
pub use application::workspace_layout::browser_origin::GuiOriginAxis;
pub use sketch::constraint_dialog::{GuiConstraintDialogKind, GuiConstraintDialogState};
pub use sketch::constraint_glyphs::{
    GuiConstraintCandidate, GuiConstraintGlyph, GuiConstraintHover,
};
pub use sketch::curvature::{GuiCurvatureAction, GuiCurvatureSettings, GuiCurvatureSliders};
pub use sketch::dimension_edit::{GuiDimensionEdit, GuiDimensionValue};
pub use sketch::inspect::{
    GuiInspectAction, GuiMeasurePanel, GuiSketchCandidate, GuiSketchContext, GuiSketchRelation,
    GuiSketchRepeat, GuiSketchSelectionContext,
};
pub use sketch::line::{GuiLineCommand, GuiLineCommandMenu, GuiSketchHud, GuiSketchHudField};
pub use sketch::move_tool::{GuiSketchMoveAction, GuiSketchMoveStage, GuiSketchMoveStatus};
pub use sketch::precise_input::{
    GuiPreciseMode, GuiPrecisePoint, GuiPreciseTarget, GuiTriadCommand,
};
pub use sketch::region_properties::GuiRegionPanel;
pub use sketch::text::{
    GuiSketchTextAction, GuiSketchTextDraft, GuiSketchTextEditorFields, GuiSketchTextFieldSources,
    GuiSketchTextFormatting, GuiSketchTextPresetId,
};
pub use sketch::trim::GuiSketchTrimAction;
mod sketch_flyouts;
mod sketch_formats;
mod sketch_tools;
mod snapshot;
mod theme;
pub use color_scheme_state::GuiColorSchemeState;
mod theme_editor;
mod theme_editor_rows;
mod theme_state;
pub use theme_state::GuiThemeState;
#[allow(unsafe_code)]
mod widget_abi;
pub use application::ribbon_customization::GuiRibbonSettingsStore;
mod extrude_handle;
mod ucs_tool;
pub use commands::{
    GuiAuthoringContext, GuiAuxiliaryGuide, GuiAuxiliaryViewRequest, GuiBaseViewRequest,
    GuiBrowserChoice, GuiCommandState, GuiDetailPropertiesEditRequest, GuiDetailViewRequest,
    GuiDocumentStorage, GuiDrawingBreakAction, GuiDrawingBreakBoundary,
    GuiDrawingBreakCreateRequest, GuiDrawingBreakDeleteRequest, GuiDrawingBreakEditRequest,
    GuiDrawingLayoutAction, GuiDrawingLine, GuiDrawingProjection, GuiDrawingSectionAction,
    GuiDrawingSectionPropertiesEditRequest, GuiDrawingSectionViewRequest, GuiDrawingShadedTriangle,
    GuiDrawingViewAlignmentMode, GuiDrawingViewAlignmentRequest, GuiExtrudeDistanceValidation,
    GuiExtrudeEditRequest, GuiExtrudePreview, GuiExtrudeProfileHit, GuiExtrudeProfileHover,
    GuiExtrudeProfilePick, GuiExtrudeReferenceExtent, GuiFilletEditRequest, GuiFilletRequest,
    GuiLayoutComponent, GuiMoveBodyRequest, GuiOffsetPlaneBase, GuiOffsetPlaneValidation,
    GuiParameterMutation, GuiPartAssetKind, GuiPreviewImage, GuiProject, GuiProjectAction,
    GuiProjectGroup, GuiProjectSettings, GuiProjectedViewRequest, GuiProjectedViewsCreateRequest,
    GuiSelectionMode, GuiShellAction, GuiShellFeatureRequest, GuiSketchLineStyle,
};
pub use engine::{
    GuiFrameEngine, GuiFrameOutput, GuiFrameRequest, GuiWindowAction, GuiWindowControls,
};
pub use extrude_handle::GuiExtrudeHandle;
pub use oblikovati_model::feature::sketch_prism::SketchPrismDirection as GuiExtrudeDirection;
pub use sketch::spline::{
    GuiSplineAction, GuiSplineContext, GuiSplineCurveContext, GuiSplinePlacementOverlay,
    GuiSplinePointContext, GuiSplineTensionDialog,
};
pub use sketch_pick_cue::{GuiModelPickCue, GuiPickCueCandidate, GuiSketchPickCue};
pub use ucs_tool::{GuiUcsAction, GuiUcsPlacementView, GuiUcsStage, GuiUcsState, GuiUcsTriad};
mod sketch_pick_cue;
pub use input::{GuiInputCapture, GuiInputEvent, GuiKey, GuiModifiers, GuiPointerButton};
pub use oblikovati_viewport::{
    GuiAtlas, GuiBatch, GuiFrame, GuiTextureKey, GuiTextureResources, GuiTextureSource, GuiVertex,
};
pub use sketch_tools::GuiSketchTool;
mod sketch_constraints;
pub use sketch_constraints::GuiSketchConstraint;

mod bend_part_dialog;
pub use bend_part_dialog::{
    GuiBendPartAction, GuiBendPartEditSeed, GuiBendPartPick, GuiBendPartPickKind,
    GuiBendPartPickMode, GuiBendPartPreview, GuiBendPartPreviewState, GuiBendPartRequest,
};
mod blend_dialog;
mod copy_components_dialog;
mod copy_object_dialog;
pub use copy_object_dialog::{
    GuiCopyObjectAction, GuiCopyObjectEditSeed, GuiCopyObjectPick, GuiCopyObjectPickMode,
    GuiCopyObjectPreview, GuiCopyObjectPreviewState, GuiCopyObjectRequest,
};
mod fit_mesh_face_dialog;
pub use fit_mesh_face_dialog::{
    GuiFitMeshFaceAction, GuiFitMeshFaceEditSeed, GuiFitMeshFacePick, GuiFitMeshFacePreview,
    GuiFitMeshFacePreviewState, GuiFitMeshFaceRequest,
};
mod boundary_patch_dialog;
pub use boundary_patch_dialog::{
    GuiBoundaryCondition, GuiBoundaryCurveRef, GuiBoundaryEdgeSet, GuiBoundaryPatchAction,
    GuiBoundaryPatchEditSeed, GuiBoundaryPatchPick, GuiBoundaryPatchPreview,
    GuiBoundaryPatchPreviewState, GuiBoundaryPatchRequest, GuiBoundaryPatchSelectionMode,
};
mod rectangular_pattern_dialog;
pub use rectangular_pattern_dialog::{
    GuiPatternBoundaryDraft, GuiPatternDirectionIndicator, GuiPatternIrregularRow,
    GuiPatternSelectionTarget, GuiRectangularPatternAction, GuiRectangularPatternEditSeed,
    GuiRectangularPatternPick, GuiRectangularPatternPickPayload, GuiRectangularPatternPreview,
    GuiRectangularPatternPreviewState, GuiRectangularPatternRequest,
};
mod chamfer_panel;
pub use chamfer_panel::{
    GuiChamferPartialState, GuiChamferPickMode, GuiChamferTab, GuiChamferV2Action,
    GuiChamferV2EditSeed, GuiChamferV2Pick, GuiChamferV2Preview, GuiChamferV2PreviewState,
    GuiChamferV2Request,
};
mod fillet_panel;
pub use fillet_panel::{
    GuiFilletCornerSetback, GuiFilletEdgeSet, GuiFilletSelectionMode, GuiFilletSharedVertex,
    GuiFilletV2Action, GuiFilletV2EditSeed, GuiFilletV2Pick, GuiFilletV2Preview,
    GuiFilletV2PreviewState, GuiFilletV2Request, GuiFilletVariablePoint,
};
mod assembly_mirror_dialog;
mod assembly_pattern_dialog;
mod circular_pattern_dialog;
mod combine_dialog;
mod delete_face_dialog;
mod dimensions;
mod direct_edit_dialog;
mod draft_dialog;
mod extend_surface_dialog;
mod extrude_dialog;
#[cfg(test)]
mod face_draft;
mod face_properties;
mod finish_dialog;
mod hole_dialog;
mod mark_dialog;
mod mirror_dialog;
mod repair_bodies_dialog;
mod replace_face_dialog;
mod sculpt_dialog;
mod simplify_dialog;
mod sketch_driven_pattern_dialog;
mod slot_dialog;
mod split_dialog;
mod stitch_dialog;
mod surface_trim_dialog;
mod thicken_offset_dialog;
mod thread_dialog;
pub use application::model_browser::feature_properties::{GuiFeatureCondition, GuiFeatureEdit};
pub use circular_pattern_dialog::{
    GuiCircularPatternAction, GuiCircularPatternAxisRef, GuiCircularPatternComputeMethod,
    GuiCircularPatternEditSeed, GuiCircularPatternInclusion, GuiCircularPatternIrregularMember,
    GuiCircularPatternOrientation, GuiCircularPatternOriginAxis, GuiCircularPatternPick,
    GuiCircularPatternPickKind, GuiCircularPatternPickTarget, GuiCircularPatternPointRef,
    GuiCircularPatternPreview, GuiCircularPatternPreviewState, GuiCircularPatternRequest,
    GuiCircularPatternSpacing,
};
pub use combine_dialog::{
    GuiCombineAction, GuiCombineEditSeed, GuiCombinePick, GuiCombinePickMode, GuiCombinePreview,
    GuiCombinePreviewState, GuiCombineRequest,
};
pub use delete_face_dialog::{
    GuiDeleteFaceAction, GuiDeleteFaceEditSeed, GuiDeleteFacePick, GuiDeleteFacePreview,
    GuiDeleteFacePreviewState, GuiDeleteFaceRequest,
};
pub use direct_edit_dialog::{
    GuiDirectEditAction, GuiDirectEditEditSeed, GuiDirectEditPick, GuiDirectEditPreview,
    GuiDirectEditPreviewState, GuiDirectEditRequest,
};
pub use draft_dialog::{
    GuiDraftAction, GuiDraftEditSeed, GuiDraftPick, GuiDraftPickTarget, GuiDraftPreview,
    GuiDraftPreviewState, GuiDraftRequest,
};
pub use extend_surface_dialog::{
    GuiExtendSurfaceAction, GuiExtendSurfaceEditSeed, GuiExtendSurfaceExtentMode,
    GuiExtendSurfacePick, GuiExtendSurfacePreview, GuiExtendSurfacePreviewState,
    GuiExtendSurfaceRequest,
};
pub use finish_dialog::{
    GuiFinishAction, GuiFinishEditSeed, GuiFinishPick, GuiFinishPreview, GuiFinishPreviewState,
    GuiFinishRequest, GuiFinishSelectionMode, GuiFinishType,
};
mod command_search;
mod export_objects_dialog;
mod extract_ifeature_dialog;
mod imate_dialog;
mod insert_ifeature_dialog;
pub use hole_dialog::{
    GuiHoleAction, GuiHoleEditSeed, GuiHolePick, GuiHolePreview, GuiHolePreviewState,
    GuiHoleRequest, GuiHoleSeatKind, GuiHoleTermination,
};
pub use imate_dialog::{
    GuiIMateAction, GuiIMateAssemblyType, GuiIMateCategory, GuiIMateEditSeed, GuiIMateMotionType,
    GuiIMatePick, GuiIMatePreview, GuiIMatePreviewState, GuiIMateRequest, GuiIMateSolution,
};
pub use insert_ifeature_dialog::{
    GuiInsertIFeatureAction, GuiInsertIFeatureCompletionMode, GuiInsertIFeatureError,
    GuiInsertIFeatureErrorKind, GuiInsertIFeatureFacePick, GuiInsertIFeaturePlacementRequest,
    GuiInsertIFeaturePositionRow, GuiInsertIFeatureSizeRow, GuiInsertIFeatureState,
    GuiInsertIFeatureStep,
};
pub use mark_dialog::{
    GuiMarkAction, GuiMarkEditSeed, GuiMarkEligibility, GuiMarkFacePick, GuiMarkGeometrySet,
    GuiMarkPreview, GuiMarkPreviewState, GuiMarkRequest, GuiMarkSketchPick,
};
pub use mirror_dialog::{
    GuiMirrorAction, GuiMirrorComputeMethod, GuiMirrorEditSeed, GuiMirrorMode,
    GuiMirrorOriginPlane, GuiMirrorPick, GuiMirrorPickKind, GuiMirrorPickTarget, GuiMirrorPlaneRef,
    GuiMirrorPreview, GuiMirrorPreviewState, GuiMirrorRequest, GuiMirrorSolidOperation,
};
pub use repair_bodies_dialog::{
    GuiRepairBodiesAction, GuiRepairBodiesEntrySeed, GuiRepairBodiesPick,
    GuiRepairEnvironmentState, GuiRepairIntersectMethod, GuiRepairIntersectTarget,
    GuiRepairNormalArrow, GuiRepairReverseMode, GuiRepairStitchMode, GuiRepairToolKind,
};
pub use replace_face_dialog::{
    GuiReplaceFaceAction, GuiReplaceFaceEditSeed, GuiReplaceFacePick, GuiReplaceFacePickMode,
    GuiReplaceFacePreview, GuiReplaceFacePreviewState, GuiReplaceFaceRequest,
};
pub use sculpt_dialog::{
    GuiSculptAction, GuiSculptEditSeed, GuiSculptPick, GuiSculptPickKind, GuiSculptPickMode,
    GuiSculptPreview, GuiSculptPreviewState, GuiSculptRequest,
};
pub use simplify_dialog::{
    GuiSimplifyAction, GuiSimplifyBodySummary, GuiSimplifyEditSeed, GuiSimplifyPick,
    GuiSimplifyPickMode, GuiSimplifyPreview, GuiSimplifyPreviewState, GuiSimplifyRequest,
};
pub use sketch_driven_pattern_dialog::{
    GuiSketchDrivenPatternAction, GuiSketchDrivenPatternAutoPoints,
    GuiSketchDrivenPatternBasePoint, GuiSketchDrivenPatternComputeMethod,
    GuiSketchDrivenPatternEditSeed, GuiSketchDrivenPatternOrientation, GuiSketchDrivenPatternPick,
    GuiSketchDrivenPatternPickKind, GuiSketchDrivenPatternPickTarget,
    GuiSketchDrivenPatternPreview, GuiSketchDrivenPatternPreviewState,
    GuiSketchDrivenPatternRequest,
};
pub use slot_dialog::{
    GuiSlotAction, GuiSlotEditSeed, GuiSlotPick, GuiSlotPreview, GuiSlotPreviewState,
    GuiSlotRequest,
};
pub use split_dialog::{
    GuiSplitAction, GuiSplitEditSeed, GuiSplitPick, GuiSplitPickKind, GuiSplitPickMode,
    GuiSplitPreview, GuiSplitPreviewState, GuiSplitRequest,
};
pub use stitch_dialog::{
    GuiStitchAction, GuiStitchEditSeed, GuiStitchFreeEdge, GuiStitchPick, GuiStitchPreview,
    GuiStitchPreviewState, GuiStitchRequest,
};
pub use surface_trim_dialog::{
    GuiSurfaceTrimAction, GuiSurfaceTrimEditSeed, GuiSurfaceTrimPick, GuiSurfaceTrimPickKind,
    GuiSurfaceTrimPickMode, GuiSurfaceTrimPreview, GuiSurfaceTrimPreviewState,
    GuiSurfaceTrimRequest,
};
pub use thicken_offset_dialog::{
    GuiThickenOffsetAction, GuiThickenOffsetEditSeed, GuiThickenOffsetPick,
    GuiThickenOffsetPreview, GuiThickenOffsetPreviewState, GuiThickenOffsetRequest,
};
pub use thread_dialog::{
    GuiThreadAction, GuiThreadEditSeed, GuiThreadPick, GuiThreadPreview, GuiThreadPreviewState,
    GuiThreadRequest,
};
pub use {assembly_mirror_dialog::*, assembly_pattern_dialog::*};
mod loft_dialog;
mod move_body_dialog;
pub use move_body_dialog::types::{
    GuiMoveBodyAxisRef, GuiMoveBodyEditSeed, GuiMoveBodyEntry, GuiMoveBodyEntryKind,
    GuiMoveBodyEntryOverlay, GuiMoveBodyPick, GuiMoveBodyPickKind, GuiMoveBodyPickTarget,
    GuiMoveBodyPreview, GuiMoveBodyPreviewState,
};
mod move_body_ribbon;
mod shell_feature_dialog;
mod shell_panel;
pub use loft_dialog::{
    GuiLoftAction, GuiLoftEditSeed, GuiLoftElement, GuiLoftPathMode, GuiLoftPlacedView,
    GuiLoftSection,
};
pub use shell_panel::{
    GuiShellOverrideSet, GuiShellPickMode, GuiShellV2Action, GuiShellV2EditSeed, GuiShellV2Pick,
    GuiShellV2Preview, GuiShellV2PreviewState, GuiShellV2Request,
};
mod feature_properties;
pub use feature_properties::FeatureOutputMode;
mod coil_dialog;
pub use coil_dialog::{
    GuiCoilAction, GuiCoilEditSeed, GuiCoilPreview, GuiCoilPreviewState, GuiCoilRequest,
};
mod emboss_dialog;
pub use emboss_dialog::{
    GuiEmbossAction, GuiEmbossEditSeed, GuiEmbossPreview, GuiEmbossPreviewState, GuiEmbossRequest,
};
mod content_center_dialog;
pub use content_center_dialog::{
    GuiContentCenterAction, GuiContentCenterCatalog, GuiContentCenterCategory,
    GuiContentCenterFamily, GuiContentCenterLookFor,
};
mod derive_dialog;
pub use derive_dialog::{
    GuiDeriveAction, GuiDeriveEditSeed, GuiDerivePreview, GuiDerivePreviewState, GuiDeriveRequest,
    GuiDeriveSourceSummary,
};
mod rib_dialog;
pub use rib_dialog::{
    GuiRibAction, GuiRibEditSeed, GuiRibPreview, GuiRibPreviewState, GuiRibRequest,
    GuiRibSketchCandidate,
};
mod decal_dialog;
pub use decal_dialog::{
    GuiDecalAction, GuiDecalEditSeed, GuiDecalImageCandidate, GuiDecalPreview,
    GuiDecalPreviewState, GuiDecalRequest,
};
mod import_dialog;
pub use import_dialog::{
    GuiImportAction, GuiImportEditSeed, GuiImportPreview, GuiImportPreviewState, GuiImportRequest,
    GuiImportSourceSummary,
};
mod assembly_bom_dialog;
mod ipart_dialog;
pub use ipart_dialog::{GuiIpartAction, GuiIpartParameterCandidate};
mod unwrap_dialog;
pub use unwrap_dialog::{
    GuiUnwrapAction, GuiUnwrapEdgeMode, GuiUnwrapEditSeed, GuiUnwrapFacePick, GuiUnwrapPreview,
    GuiUnwrapPreviewState, GuiUnwrapRequest,
};
mod ruled_surface_dialog;
pub use ruled_surface_dialog::{
    GuiRuledSurfaceAction, GuiRuledSurfaceArrow, GuiRuledSurfaceEditSeed, GuiRuledSurfacePick,
    GuiRuledSurfacePickTarget, GuiRuledSurfacePreview, GuiRuledSurfacePreviewState,
    GuiRuledSurfaceRequest,
};
mod revolve_dialog;
pub use revolve_dialog::{
    GuiRevolveAction, GuiRevolveEditSeed, GuiRevolveExtent, GuiRevolvePreview,
    GuiRevolvePreviewState, GuiRevolveRequest,
};
mod sweep_dialog;
pub use sweep_dialog::{
    GuiSweepAction, GuiSweepEditSeed, GuiSweepOrientation, GuiSweepOutput, GuiSweepPresetStore,
    GuiSweepPreview, GuiSweepPreviewState, GuiSweepProfile, GuiSweepRequest,
};
mod shell_ribbon;
pub use face_properties::GuiFaceProperties;
mod marking_menu;
mod marking_menu_layout;
mod offset_plane;
mod part_context_menu;
mod work_axis_action;
mod work_point;
pub use dimensions::*;
pub use work_axis_action::{GuiWorkAxisAction, GuiWorkAxisDisplay, GuiWorkAxisMode};
mod dimension_labels;
pub use application::view_visibility::*;
pub use application::workspace_layout::object_visibility::GuiOverlayCategory;
pub use dimension_labels::{GuiDimensionLabel, GuiDimensionLabelRole};
mod clear_appearance;
mod constraint_settings_ui;
#[cfg(test)]
#[path = "../tests/context/parallel.rs"]
mod context_parallel_tests;
#[allow(unsafe_code)]
mod detached_drawing;
mod icons;
mod part_options_ui;
mod popup_press;
mod sketch_delete;
mod sketch_options_hud;
mod sketch_options_ui;
mod ui_scale;
mod window_frame;
pub use detached_drawing::{GuiDetachedDrawing, GuiDetachedDrawingFrame, drawing_preview_frame};
mod freeform_align_dialog;
mod freeform_bridge_dialog;
mod freeform_crease_dialog;
mod freeform_make_uniform_dialog;
mod freeform_merge_edges_dialog;
mod freeform_subdivide_dialog;
mod freeform_weld_vertices_dialog;
mod helical_curve_dialog;
mod model_state_table;
mod model_state_table_acceptance;
mod model_state_table_cells;
mod model_state_table_extra;
mod model_state_table_rows;
