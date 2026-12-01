// SPDX-License-Identifier: GPL-2.0-only
//! Snapshot of command availability and validation.
use super::*;
pub use methods::{GuiAuthoringContext, GuiWindowChrome};
use oblikovati_model::document_sketch::DocumentSketchId;
use oblikovati_model::sketch::SketchEntityId;
/// Command availability derived from the active document owner.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiCommandState {
    /// The application window is maximized by the desktop.
    pub window_maximized: bool,
    /// The owner of the window frame controls; a browser host has none to draw.
    pub window_chrome: GuiWindowChrome,
    pub selection_mode: GuiSelectionMode,
    pub histories: Vec<oblikovati_api::wire::TransactionHistory>,
    pub selection_filter: Option<crate::GuiSelectionFilter>,
    /// Per-environment marking-menu settings owned by the desktop.
    pub marking_menus: Option<oblikovati_model::marking_menu::MarkingMenus>,
    /// Marking menu for the current sketch environment.
    pub sketch_marking_menu: Option<oblikovati_api::wire::MarkingMenuView>,
    /// Render sketch marking commands as a classic linear menu.
    pub sketch_classic_menu: bool,
    /// Saved presentation of canvas marking-menu commands.
    pub marking_menu_display: oblikovati_model::marking_menu::MarkingMenuDisplay,
    /// The owner's effective shortcut state for a customization draft.
    pub keymap: Option<oblikovati_model::keymap::Keymap>,
    /// Bindable commands currently provided by the desktop owner.
    pub keymap_bindings: Vec<oblikovati_api::wire::BindingInfo>,
    /// Pointer coordinates in the current document’s displayed length unit.
    pub viewport_coordinates: Option<[f64; 2]>,
    /// Camera magnification as a percentage of the default camera scale.
    pub viewport_zoom_percent: Option<u64>,
    pub document_units: Option<oblikovati_api::wire::DocumentUnitsInfo>,
    pub ui_scale: Option<oblikovati_model::ui_scale::UiScaleOptions>,
    pub dimension_labels: Vec<crate::GuiDimensionLabel>,
    pub dimension_draft: Option<crate::GuiDimensionDraft>,
    pub sketch_selection: oblikovati_viewport::ViewportSketchSelection,
    /// Selected sketch dimensional constraints `(sketch_id, constraint_id)` for highlight and menus.
    pub selected_sketch_dimensions: Vec<(u64, u64)>,
    /// Effective sketch authoring settings for the active document.
    pub document_sketch_settings: Option<oblikovati_api::types::SketchSettings>,
    /// Applied scope for the active sketch session, if available.
    pub sketch_inference_scope: Option<oblikovati_api::wire::SketchInferenceScopeView>,
    /// Explain an invalid saved selection until a replacement is accepted.
    pub sketch_inference_scope_error: Option<String>,
    /// Transient type cue for a checked canvas pick.
    pub sketch_pick_cue: Option<crate::GuiSketchPickCue>,
    /// Transient type cue for a checked model face pick.
    pub model_pick_cue: Option<crate::GuiModelPickCue>,
    /// The picked point remains the toolbar anchor until the selected face changes.
    pub face_toolbar_anchor: Option<crate::GuiModelPickCue>,
    pub sketch_block_names: Vec<String>,
    pub sketch_block_created: Option<String>,
    pub sketch_block: crate::GuiSketchBlockState,
    pub sketch_block_placement: Option<crate::GuiSketchBlockPlacementStatus>,
    pub sketch_pattern_created: Option<(u64, bool)>,
    /// The host provides the rectangular sketch-pattern command.
    pub sketch_pattern_available: bool,
    pub active_sketch: Option<oblikovati_model::document_sketch::DocumentSketchId>,
    /// The current sketch plane, used to project display-only axes.
    pub active_sketch_plane: Option<oblikovati_model::sketch::SketchPlane>,
    /// Sketch axes projected into framebuffer pixels by the desktop frame.
    pub sketch_axes: Vec<[[i32; 2]; 2]>,
    /// Projected active-sketch minor and major grid lines.
    pub sketch_grid: crate::GuiSketchGrid,
    pub color_scheme: Option<crate::GuiColorSchemeState>,
    pub theme: Option<crate::GuiThemeState>,
    pub browser: Option<crate::GuiModelBrowser>,
    /// Exact stable key of the selected body in the active document.
    pub selected_body_key: Option<String>,
    /// Exact keys of all selected bodies, in selection order.
    pub selected_body_keys: Vec<String>,
    /// Current exact face references and whether each has an override.
    pub selected_face_appearances: Vec<(String, bool)>,
    pub documents: Vec<oblikovati_api::wire::DocumentInfo>,
    /// Active model-state names, keyed by document identity.
    pub document_model_states: std::collections::BTreeMap<u64, String>,
    pub document_storage: std::collections::BTreeMap<u64, GuiDocumentStorage>,
    /// Current drawing recipes, including drawings in detached windows.
    pub drawing_documents:
        std::collections::BTreeMap<u64, oblikovati_model::drawing::DrawingDocument>,
    pub drawing_projections: std::collections::BTreeMap<u64, GuiDrawingProjection>,
    /// Whether the active drawing uses frozen saved views.
    pub drawing_updates_deferred: bool,
    pub prompts: oblikovati_model::application_prompts::PromptPreferences,
    pub projects: Vec<GuiProject>,
    /// Completion of a specific project file request, with the registered location or error.
    pub project_file_result: Option<(u64, Result<String, String>)>,
    /// Native template files in the selected project, if it supplies a catalog.
    pub project_templates: std::sync::Arc<[crate::GuiProjectTemplate]>,
    /// Changes when the active project's catalog is rebuilt.
    pub project_template_revision: u64,
    pub project_template_issue: Option<String>,
    /// The component awaiting acknowledgement before a populated drawing is created.
    pub layout_warning: Option<String>,
    /// What a new document from each template measures as a file, in bytes.
    pub template_sizes: Vec<(crate::GuiTemplateKind, u64)>,
    /// Error retained for the chooser when template sizes cannot be inspected.
    pub template_size_issue: Option<String>,
    /// Material information read from the creation recipe for each Part template.
    pub template_materials: Vec<crate::GuiTemplateMaterialEntry>,
    pub document: Option<u64>,
    pub document_type: Option<oblikovati_api::types::DocumentType>,
    pub parameters: Vec<oblikovati_api::wire::ParameterInfo>,
    /// Typed document metadata for the iProperties editor.
    pub document_properties: Vec<oblikovati_api::wire::PropertyInfo>,
    /// Open sketch Dimension Properties dialog target, if any.
    pub dimension_properties: Option<crate::GuiDimensionPropertiesSnapshot>,
    /// Active document's sketch dimension display mode.
    pub dimension_display_type: oblikovati_api::types::DimensionDisplayType,
    /// Component occurrence tree projected for the Assembly Bill of Materials window.
    pub assembly_bom_components: Vec<oblikovati_model::assembly_bom::BomSourceComponent>,
    /// The active part model-state property table.
    pub model_state_table: Option<std::sync::Arc<oblikovati_api::wire::ModelStateTableView>>,
    /// Completion of a specific table edit request, including host failures.
    pub model_state_table_ack: Option<(u64, u64, Result<(), String>)>,
    /// The last checked table draft and its diagnostics.
    pub model_state_verification: Option<(
        u64,
        oblikovati_api::wire::SetModelStateTableArgs,
        oblikovati_api::wire::ModelStateTableVerification,
    )>,
    pub authoring: GuiAuthoringContext,
    pub undo_label: Option<String>,
    pub redo_label: Option<String>,
    /// Every step that can be undone, oldest first.
    pub undo_labels: Vec<String>,
    pub transaction_open: bool,
    /// The owner has a certified extrusion service.
    pub extrude_available: bool,
    /// The owner has accepted an extrusion preview for the active document.
    pub extrude_preview_active: bool,
    /// Current certified Sweep preview for the active document.
    pub loft_sections: Vec<crate::GuiLoftSection>,
    pub loft_center_line: Option<String>,
    pub loft_placed: Option<crate::GuiLoftPlacedView>,
    pub loft_takeoff_dirty: bool,
    pub loft_edit_warning: Option<String>,
    pub loft_preview: Option<Result<(), String>>,
    pub sweep_preview: Option<crate::GuiSweepPreviewState>,
    pub revolve_preview: Option<crate::GuiRevolvePreviewState>,
    pub coil_preview: Option<crate::GuiCoilPreviewState>,
    pub emboss_preview: Option<crate::GuiEmbossPreviewState>,
    pub content_center_catalog: crate::GuiContentCenterCatalog,
    pub derive_preview: Option<crate::GuiDerivePreviewState>,
    pub derive_source: Option<crate::GuiDeriveSourceSummary>,
    pub rib_preview: Option<crate::GuiRibPreviewState>,
    pub rib_sketches: Vec<crate::GuiRibSketchCandidate>,
    pub decal_preview: Option<crate::GuiDecalPreviewState>,
    pub decal_images: Vec<crate::GuiDecalImageCandidate>,
    pub import_preview: Option<crate::GuiImportPreviewState>,
    pub import_source: Option<crate::GuiImportSourceSummary>,
    pub unwrap_preview: Option<crate::GuiUnwrapPreviewState>,
    pub unwrap_pick: Option<crate::GuiUnwrapFacePick>,
    pub hole_preview: Option<crate::GuiHolePreviewState>,
    pub hole_pick: Option<crate::GuiHolePick>,
    pub slot_preview: Option<crate::GuiSlotPreviewState>,
    pub slot_pick: Option<crate::GuiSlotPick>,
    pub combine_preview: Option<crate::GuiCombinePreviewState>,
    pub combine_pick: Option<crate::GuiCombinePick>,
    pub draft_preview: Option<crate::GuiDraftPreviewState>,
    pub draft_pick: Option<crate::GuiDraftPick>,
    pub has_threadable_faces: bool,
    pub thread_preview: Option<crate::GuiThreadPreviewState>,
    pub thread_pick: Option<crate::GuiThreadPick>,
    pub delete_face_preview: Option<crate::GuiDeleteFacePreviewState>,
    pub delete_face_pick: Option<crate::GuiDeleteFacePick>,
    pub replace_face_preview: Option<crate::GuiReplaceFacePreviewState>,
    pub replace_face_pick: Option<crate::GuiReplaceFacePick>,
    pub thicken_offset_preview: Option<crate::GuiThickenOffsetPreviewState>,
    pub thicken_offset_pick: Option<crate::GuiThickenOffsetPick>,
    pub stitch_preview: Option<crate::GuiStitchPreviewState>,
    pub stitch_pick: Option<crate::GuiStitchPick>,
    pub direct_edit_preview: Option<crate::GuiDirectEditPreviewState>,
    pub direct_edit_pick: Option<crate::GuiDirectEditPick>,
    pub split_preview: Option<crate::GuiSplitPreviewState>,
    pub split_pick: Option<crate::GuiSplitPick>,
    pub surface_trim_preview: Option<crate::GuiSurfaceTrimPreviewState>,
    pub surface_trim_pick: Option<crate::GuiSurfaceTrimPick>,
    pub sculpt_preview: Option<crate::GuiSculptPreviewState>,
    pub sculpt_pick: Option<crate::GuiSculptPick>,
    pub mark_eligibility: crate::GuiMarkEligibility,
    pub mark_preview: Option<crate::GuiMarkPreviewState>,
    pub mark_face_pick: Option<crate::GuiMarkFacePick>,
    pub mark_sketch_pick: Option<crate::GuiMarkSketchPick>,
    pub finish_preview: Option<crate::GuiFinishPreviewState>,
    pub finish_pick: Option<crate::GuiFinishPick>,
    pub imate_preview: Option<crate::GuiIMatePreviewState>,
    pub imate_pick: Option<crate::GuiIMatePick>,
    pub export_objects: Option<crate::GuiExportObjectsState>,
    pub extract_ifeature_state: Option<crate::GuiExtractIFeatureState>,
    pub extract_ifeature_pick: Option<crate::GuiExtractIFeaturePick>,
    pub insert_ifeature_state: Option<crate::GuiInsertIFeatureState>,
    pub insert_ifeature_pick: Option<crate::GuiInsertIFeatureFacePick>,
    pub insert_ifeature_error: Option<crate::GuiInsertIFeatureError>,
    pub shape_generator: Option<crate::GuiShapeGeneratorState>,
    pub ruled_surface_preview: Option<crate::GuiRuledSurfacePreviewState>,
    pub ruled_surface_pick: Option<crate::GuiRuledSurfacePick>,
    pub ucs: crate::GuiUcsState,
    pub extend_surface_preview: Option<crate::GuiExtendSurfacePreviewState>,
    pub extend_surface_pick: Option<crate::GuiExtendSurfacePick>,
    pub boundary_patch_preview: Option<crate::GuiBoundaryPatchPreviewState>,
    pub boundary_patch_pick: Option<crate::GuiBoundaryPatchPick>,
    pub circular_pattern_preview: Option<crate::GuiCircularPatternPreviewState>,
    pub circular_pattern_pick: Option<crate::GuiCircularPatternPick>,
    pub mirror_preview: Option<crate::GuiMirrorPreviewState>,
    pub mirror_pick: Option<crate::GuiMirrorPick>,
    pub has_mesh_bodies: bool,
    pub fit_mesh_face_preview: Option<crate::GuiFitMeshFacePreviewState>,
    pub fit_mesh_face_pick: Option<crate::GuiFitMeshFacePick>,
    pub simplify_preview: Option<crate::GuiSimplifyPreviewState>,
    pub simplify_pick: Option<crate::GuiSimplifyPick>,
    pub rectangular_pattern_preview: Option<crate::GuiRectangularPatternPreviewState>,
    pub rectangular_pattern_pick: Option<crate::GuiRectangularPatternPick>,
    pub rectangular_pattern_active: bool,
    pub sketch_driven_pattern_preview: Option<crate::GuiSketchDrivenPatternPreviewState>,
    pub sketch_driven_pattern_pick: Option<crate::GuiSketchDrivenPatternPick>,
    pub copy_components: Option<crate::GuiCopyComponentsState>,
    pub assembly_placement: Option<crate::GuiAssemblyPlacementState>,
    pub assembly_free_move: Option<crate::GuiAssemblyFreeMoveState>,
    pub copy_object_preview: Option<crate::GuiCopyObjectPreviewState>,
    pub copy_object_pick: Option<crate::GuiCopyObjectPick>,
    pub bend_part_preview: Option<crate::GuiBendPartPreviewState>,
    pub bend_part_pick: Option<crate::GuiBendPartPick>,
    pub repair_environment: Option<crate::GuiRepairEnvironmentState>,
    pub repair_bodies_pick: Option<crate::GuiRepairBodiesPick>,
    pub repair_bodies_dialog_active: bool,
    pub fillet_v2_preview: Option<crate::GuiFilletV2PreviewState>,
    pub fillet_v2_pick: Option<crate::GuiFilletV2Pick>,
    pub chamfer_v2_preview: Option<crate::GuiChamferV2PreviewState>,
    pub chamfer_v2_pick: Option<crate::GuiChamferV2Pick>,
    pub shell_v2_preview: Option<crate::GuiShellV2PreviewState>,
    pub shell_v2_pick: Option<crate::GuiShellV2Pick>,
    pub move_body_preview: Option<crate::GuiMoveBodyPreviewState>,
    pub move_body_pick: Option<crate::GuiMoveBodyPick>,
    pub section_view: crate::GuiSectionViewState,
    /// Selected named solid face reference key when a model face is chosen.
    pub selected_model_face: Option<Vec<u8>>,
    /// The exact extrusion draft accepted for preview at this document generation.
    pub extrude_draft_preview: Option<crate::GuiExtrudePreview>,
    pub extrude_profile_pick: Option<crate::GuiExtrudeProfileHit>,
    pub extrude_profile_hover: Option<crate::GuiExtrudeProfileHover>,
    pub extrude_handle: Option<crate::GuiExtrudeHandle>,
    /// The owner-validated distance for the current document generation.
    pub extrude_distance_validation: Option<crate::GuiExtrudeDistanceValidation>,
    /// The owner-validated offset for the current document generation.
    pub offset_plane_validation: Option<crate::GuiOffsetPlaneValidation>,
    /// The running Line command reads the keyboard before any GUI widget does.
    pub sketch_tool_keyboard: bool,
    pub dimension_tool_active: bool,
    /// Active linear orientation choice while General Dimension awaits placement.
    pub dimension_orientation: Option<String>,
    /// Active circular curve type choice while General Dimension awaits placement.
    pub dimension_type: Option<crate::GuiDimensionTypeMenu>,
    /// Diagnostic when converting a driven dimension to Normal would over-constrain the sketch.
    pub driven_style_error: Option<String>,
    /// Active sketch-mode selection priority (Shift+F10).
    pub sketch_selection_priority: crate::GuiSketchSelectionPriority,
    /// Monotonic token incremented whenever Shift+F10 opens the selection priority popup.
    pub sketch_selection_priority_menu: u64,
    /// A running command has no field for what is typed, so it opens the command box.
    pub takes_command_alias: bool,
    /// Alias text entered while a sketch is ready for a command.
    pub sketch_alias: Option<String>,
    /// The edited sketch's remaining freedom; `None` outside a sketch.
    pub dimensions_needed: Option<usize>,
    pub sketch_hud: Option<crate::GuiSketchHud>,
    pub sketch_placement_failure: Option<crate::GuiSketchPlacementFailure>,
    /// Projected by the frame, which owns the camera.
    pub constraint_glyphs: Vec<crate::GuiConstraintGlyph>,
    /// Whether the edited sketch currently shows degrees-of-freedom indicators.
    pub degrees_of_freedom_shown: bool,
    /// Projected red freedom indicators for the edited sketch.
    pub freedom_indicators: Vec<crate::GuiFreedomIndicator>,
    pub constraint_dialog: Option<crate::GuiConstraintDialogState>,
    pub active_sketch_constraint: Option<crate::GuiSketchConstraint>,
    pub active_sketch_constraint_picks: usize,
    pub sketch_ellipse_axis_preview: Option<[[i32; 2]; 2]>,
    /// A running command that accepts typed points; the frame adds the triad's pixels.
    pub precise_target: Option<crate::GuiPreciseTarget>,
    /// New points are center points.
    pub center_point_format: bool,
    /// What the pointer was on when the canvas menu was asked for.
    pub sketch_context: Option<crate::GuiSketchContext>,
    pub curvature_settings: Option<crate::GuiCurvatureSettings>,
    pub spline_tension: Option<crate::GuiSplineTensionDialog>,
    pub spline_placement: Option<crate::GuiSplinePlacementOverlay>,
    pub spline_cv: crate::GuiSplineCvState,
    /// The command the canvas menu offers to run again.
    pub repeat_command: Option<crate::GuiSketchRepeat>,
    pub line_command: Option<crate::GuiLineCommandMenu>,
    pub sketch_options: Option<oblikovati_model::application_options::SketchApplicationOptions>,
    pub part_options: Option<oblikovati_model::application_options::PartApplicationOptions>,
    /// A sketch is open with no command running: the canvas offers its own menu.
    pub sketch_at_ready: bool,
    /// Whether all 2D sketch constraint glyphs are currently shown (F8 / Show Constraints).
    pub sketch_constraints_shown: bool,
    /// Surrounding part bodies are temporarily hidden for the active sketch.
    pub sketch_isolated: bool,
    /// Current canvas move stage when the Move tool is open.
    pub sketch_move: Option<crate::GuiSketchMoveStatus>,
    /// Current canvas copy stage when the Copy tool is open.
    pub sketch_copy: Option<crate::GuiSketchCopyStatus>,
    pub sketch_rotate: Option<crate::GuiSketchRotateStatus>,
    pub sketch_circular_pattern: Option<crate::GuiSketchCircularPatternStatus>,
    pub sketch_scale: Option<crate::GuiSketchScaleStatus>,
    pub sketch_stretch: Option<crate::GuiSketchStretchStatus>,
    pub sketch_mirror: Option<crate::GuiSketchMirrorStatus>,
    pub prompt_rows: Vec<crate::GuiPromptRow>,
    pub sketch_chamfer: Option<crate::GuiSketchChamferStatus>,
    pub sketch_fillet: Option<crate::GuiSketchFilletStatus>,
    pub auto_dimension: Option<crate::GuiAutoDimensionStatus>,
    pub sketch_trim_active: bool,
    pub sketch_extend_active: bool,
    pub sketch_split_active: bool,
    pub sketch_offset: Option<crate::GuiSketchOffsetStatus>,
    pub sketch_project_geometry: Option<crate::GuiSketchProjectGeometryMode>,
    pub sketch_projection_flyout_open: bool,
    pub sketch_cut_edges_diagnostic: Option<crate::GuiCutEdgesDiagnostic>,
    pub sketch_text: Option<crate::GuiSketchTextDraft>,
    pub sketch_geometry_text: Option<crate::GuiSketchGeometryTextDraft>,
    pub sketch_text_existing: bool,
    pub sketch_text_preset: Option<crate::GuiSketchTextPresetId>,
    pub sketch_text_font_families: Option<std::sync::Arc<[String]>>,
    pub sketch_text_field_sources: Option<std::sync::Arc<crate::GuiSketchTextFieldSources>>,
    pub sketch_text_editor_fields: Option<std::sync::Arc<crate::GuiSketchTextEditorFields>>,
    pub origin_planes: Vec<crate::GuiOriginPlane>,
    pub origin_visibility: oblikovati_model::origin_visibility::OriginVisibility,
    /// Active Work Point construction workflow state and grounded triad projection.
    pub work_point: Option<crate::GuiWorkPointState>,
    /// Visible evaluated Work Points projected into framebuffer pixels.
    pub work_points: Vec<crate::GuiWorkPointMarker>,
    /// The chosen browser row's outline in the view, in pixels: a solid's edges or a sketch.
    pub feature_edges: Vec<[[i32; 2]; 2]>,
    /// Projected display segments grouped by the selected exact edge.
    pub selected_edge_outlines: Vec<Vec<[[i32; 2]; 2]>>,
    pub origin_axes: Vec<crate::GuiOriginAxis>,
    pub origin_center: Option<[i32; 2]>,
    /// Active status prompt while an interactive Work Axis command is running.
    pub work_axis_prompt: Option<String>,
    /// Projected visible user work axes and their browser selection highlight state.
    pub work_axes: Vec<crate::GuiWorkAxisDisplay>,
    /// What the owner read from the file an Open dialog has selected.
    pub inspected_file: Option<crate::GuiInspectedFile>,
    /// A face of the model is chosen in the view.
    pub model_face_chosen: bool,
    /// Current exact solid edge selection count.
    pub selected_edge_count: usize,
    /// Generation of the active document for generation-scoped feature drafts.
    pub document_generation: Option<u64>,
    /// Certified part feature replay is configured for this document.
    pub certified_part_feature_available: bool,
    /// Current exact edge keys and document generation for a fillet draft.
    pub fillet_selection: Option<(u64, Vec<Vec<u8>>)>,
    pub fillet_available: bool,
    /// The selected work plane or face has a current planar frame.
    pub look_at_available: bool,
    /// Latest viewport pick routed to the active Work Plane constructor.
    pub work_plane_pick: Option<crate::GuiWorkPlaneViewportPick>,
    /// True when a transient live Work Plane preview is displayed in the viewport.
    pub work_plane_preview_active: bool,
    /// A selected model entity can define an orientation pivot.
    pub orientation_selection_available: bool,
    /// The saved orientation control selection pivot preference.
    pub orientation_selection_locked: bool,
    /// How the view looks at the model, for the orientation control.
    pub view_axes: Option<crate::GuiViewAxes>,
    pub document_windows: Vec<crate::GuiDocumentWindow>,
    pub active_window: Option<u64>,
    pub recent_documents: Vec<crate::GuiRecentDocument>,
    pub measure: Option<crate::GuiMeasurePanel>,
    pub face_properties: Option<crate::GuiFaceProperties>,
    pub view_visibility: crate::GuiViewVisibilityState,
    pub region_properties: Option<crate::GuiRegionPanel>,
    pub sketch_delete_available: bool,
    pub sketch_format_available: bool,
    pub sketch_formats: oblikovati_api::types::SketchFormatModes,
    pub sketch_geometry_format: crate::GuiSketchGeometryFormatState,
    pub sketch_entity_format: crate::GuiSketchEntityFormatState,
    /// Active Freeform feature being edited in the Freeform environment, if any.
    pub active_freeform_feature: Option<oblikovati_model::feature::FeatureId>,
    /// True when Toggle Smooth has switched the active Freeform display to faceted control-cage view.
    pub freeform_faceted_display: bool,
    /// Whether the active Freeform editing display is currently translucent (#3918).
    pub freeform_translucent: bool,
    /// Whether Select Through is active (highlighted) in the Freeform environment.
    pub freeform_select_through: bool,
    /// Live Crease / Uncrease Edges selection and creased-edge counts (#3918).
    pub freeform_crease: Option<crate::GuiFreeformCreaseState>,
    /// Live Freeform Bridge selection, preview, and committed bridge counts (#3918).
    pub freeform_bridge: Option<crate::GuiFreeformBridgeState>,
    /// Generation-scoped preview snapshot for the active Freeform Subdivide draft (#3918).
    pub freeform_subdivide_preview: Option<crate::GuiFreeformSubdividePreviewState>,
    /// Latest freeform face pick routed to the active Freeform Subdivide dialog (#3918).
    pub freeform_subdivide_pick: Option<crate::GuiFreeformSubdividePick>,
    /// Live Freeform Match Edge selection, tolerance, continuity, and preview state (#3918).
    pub freeform_match_edge: Option<crate::GuiFreeformMatchEdgeState>,
    /// Live Weld Vertices selection and accepted-weld counts (#3918).
    pub freeform_weld: Option<crate::GuiFreeformWeldState>,
    /// Live Freeform Make Uniform selection and mesh revision state (#3918).
    pub freeform_make_uniform: Option<crate::GuiFreeformMakeUniformState>,
    /// Live Freeform Align Form mode, selectors, preview, and committed alignment count (#3918).
    pub freeform_align: Option<crate::GuiFreeformAlignState>,
    /// Live Freeform Edit Form selection, mode, space, and manipulator state (#3918).
    pub freeform_edit_form: Option<crate::GuiFreeformEditFormState>,
    /// True while the Freeform Box dialog is open for placement/center picking.
    pub freeform_box_active: bool,
    /// Generation-scoped preview snapshot for the active Freeform Box draft.
    pub freeform_box_preview: Option<crate::GuiFreeformBoxPreviewState>,
    /// Latest plane or center pick routed to the active Freeform Box dialog.
    pub freeform_box_pick: Option<crate::GuiFreeformBoxPick>,
    /// True while the Freeform Sphere dialog is open for placement/center picking.
    pub freeform_sphere_active: bool,
    /// Generation-scoped preview snapshot for the active Freeform Sphere draft.
    pub freeform_sphere_preview: Option<crate::GuiFreeformSpherePreviewState>,
    /// Latest plane or center pick routed to the active Freeform Sphere dialog.
    pub freeform_sphere_pick: Option<crate::GuiFreeformSpherePick>,
    /// True while the Freeform Cylinder dialog is open for placement/center picking.
    pub freeform_cylinder_active: bool,
    /// Generation-scoped preview snapshot for the active Freeform Cylinder draft.
    pub freeform_cylinder_preview: Option<crate::GuiFreeformCylinderPreviewState>,
    /// Latest plane or center pick routed to the active Freeform Cylinder dialog.
    pub freeform_cylinder_pick: Option<crate::GuiFreeformCylinderPick>,
    /// True while the Freeform Torus dialog is open for placement/center picking.
    pub freeform_torus_active: bool,
    /// Generation-scoped preview snapshot for the active Freeform Torus draft.
    pub freeform_torus_preview: Option<crate::GuiFreeformTorusPreviewState>,
    /// Latest plane or center pick routed to the active Freeform Torus dialog.
    pub freeform_torus_pick: Option<crate::GuiFreeformTorusPick>,
    /// True while the Freeform Quadball dialog is open for placement/center picking.
    pub freeform_quadball_active: bool,
    /// Generation-scoped preview snapshot for the active Freeform Quadball draft.
    pub freeform_quadball_preview: Option<crate::GuiFreeformQuadballPreviewState>,
    /// Latest plane or center pick routed to the active Freeform Quadball dialog.
    pub freeform_quadball_pick: Option<crate::GuiFreeformQuadballPick>,
    /// True while the Freeform Plane dialog is open for placement/center picking.
    pub freeform_plane_active: bool,
    /// Generation-scoped preview snapshot for the active Freeform Plane draft.
    pub freeform_plane_preview: Option<crate::GuiFreeformPlanePreviewState>,
    /// Latest plane or center pick routed to the active Freeform Plane dialog.
    pub freeform_plane_pick: Option<crate::GuiFreeformPlanePick>,
    /// True while the Freeform Add Distance dialog is open for entity/plane picking.
    pub freeform_add_distance_active: bool,
    /// Generation-scoped preview snapshot for the active Freeform Add Distance draft.
    pub freeform_add_distance_preview: Option<crate::GuiFreeformAddDistancePreviewState>,
    /// Latest entity or plane pick routed to the active Freeform Add Distance dialog.
    pub freeform_add_distance_pick: Option<crate::GuiFreeformAddDistancePick>,
    /// Visible distance annotations attached to the active Freeform editing session.
    pub freeform_distance_annotations: Vec<crate::GuiFreeformDistanceAnnotation>,
    /// True while the Freeform Thicken dialog is open for body/axis picking.
    pub freeform_thicken_active: bool,
    /// Generation-scoped preview snapshot for the active Freeform Thicken draft.
    pub freeform_thicken_preview: Option<crate::GuiFreeformThickenPreviewState>,
    /// Latest body or axis pick routed to the active Freeform Thicken dialog.
    pub freeform_thicken_pick: Option<crate::GuiFreeformThickenPick>,
    /// True while the Convert to Freeform dialog is open for planar face picking.
    pub freeform_convert_active: bool,
    /// Generation-scoped preview snapshot for the active Convert to Freeform draft.
    pub freeform_convert_preview: Option<crate::GuiFreeformConvertPreviewState>,
    /// Latest planar face pick routed to the active Convert to Freeform dialog.
    pub freeform_convert_pick: Option<crate::GuiFreeformConvertPick>,
    /// True while the Freeform Insert Edge dialog is open for edge picking.
    pub freeform_insert_edge_active: bool,
    /// Generation-scoped preview snapshot for the active Freeform Insert Edge draft.
    pub freeform_insert_edge_preview: Option<crate::GuiFreeformInsertEdgePreviewState>,
    /// Latest edge pick routed to the active Freeform Insert Edge dialog.
    pub freeform_insert_edge_pick: Option<crate::GuiFreeformInsertEdgePick>,
    /// Latest face pick routed to the active Freeform Symmetry dialog.
    pub freeform_symmetry_pick: Option<crate::GuiFreeformSymmetryPick>,
    /// Live state for the active Freeform Flatten dialog (#3918).
    pub freeform_flatten: Option<crate::GuiFreeformFlattenState>,
    pub freeform_mirror_active: bool,
    pub freeform_mirror_preview: Option<crate::GuiFreeformMirrorPreviewState>,
    pub freeform_mirror_pick: Option<crate::GuiFreeformMirrorPick>,
    pub sketch_polygon: Option<crate::GuiSketchPolygonStatus>,
    pub sketch_equation_curve: Option<crate::GuiSketchEquationCurveStatus>,
    pub assembly_constraint: Option<crate::GuiAssemblyConstraintState>,
    pub assembly_in_place: Option<crate::GuiAssemblyInPlaceState>,
    pub assembly_joint: Option<crate::GuiAssemblyJointState>,
    pub assembly_mirror_pick: Option<crate::GuiAssemblyMirrorPick>,
    pub assembly_pattern_active: bool,
    pub assembly_pattern_pick: Option<crate::GuiAssemblyPatternPick>,
    /// Latest browser origin axis or Center Point pick routed to Assembly Pattern Component.
    pub assembly_pattern_origin_pick: Option<(u64, crate::GuiAssemblyPatternOriginPick)>,
    /// Live preview state for the active Assembly Component Pattern draft.
    pub assembly_pattern_preview: Option<crate::GuiAssemblyPatternPreview>,
    pub active_spatial_sketch: Option<oblikovati_model::document_sketch::DocumentSketchId>,
    pub helical_curve_preview: Option<crate::GuiHelicalCurvePreviewState>,
    pub helical_curve_pick: Option<crate::GuiHelicalCurveViewportPick>,
    pub context_helix: Option<(DocumentSketchId, SketchEntityId)>,
    pub spatial_line: Option<crate::GuiSpatialLineState>,
    /// Active document-loading progress modal; `None` once loading completes.
    pub document_loading: Option<crate::GuiDocumentLoadingState>,
    pub sketch_coordinate_system: crate::GuiSketchCoordState,
    pub sketch_doctor: crate::GuiSketchDoctorState,
    pub sketch_acad_import: crate::GuiSketchAcadImportState,
}

#[path = "state_methods.rs"]
mod methods;
