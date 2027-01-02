// SPDX-License-Identifier: GPL-2.0-only
//! What the window keeps from one frame to the next.

use super::{
    client_graphics, document_projection, edited_sketch, marking_menu, model_selection, navigation,
    section_view_planes, selection_presentation, shell_actions, sketch_marks, sketch_overlay,
    sketch_preview, sketch_tool_input, viewport_pick, work_overlay,
};
use oblikovati_foundation::{Defect, DocumentId};
use oblikovati_gui::BrowserFeatureRow;
use oblikovati_viewport::ViewportEvent;

/// The document, its generation, the clipping planes, and the open sketch: a hidden sketch is in
/// the scene only during its edit. The last values tell if the scene has only that sketch, and if the
/// front window hides the model.
pub(super) type SceneStamp = (
    (DocumentId, u64, u64),
    Option<super::edited_sketch::EditedSketch>,
    [bool; 2],
);

/// Per-frame and transient UI/window state grouped on [`DesktopRuntime`].
#[derive(Default)]
pub(super) struct RuntimeFrameState {
    pub(super) last_scene_stamp: Option<SceneStamp>,
    pub(super) scene_dirty: bool,
    /// Slice Graphics cuts the view at the plane of the open sketch.
    pub(super) slices_graphics: bool,
    /// The section cuts of the last scene that have no cap.
    pub(super) cap_defects: Vec<Defect>,
    /// The feature whose sizes the open panel changes.
    pub(super) edited_assembly_feature: Option<u64>,
    /// The last told problem of each component; the user reads the same one a single time.
    pub(super) component_problems: Vec<String>,
    pub(super) camera_dirty: bool,
    pub(super) browser_rows: Vec<BrowserFeatureRow>,
    /// The row that Find in Browser shows.
    pub(super) browser_find: Option<super::find_in_browser::BrowserFind>,
    pub(super) pending_events: Vec<ViewportEvent>,
    /// The GUI got a pointer button, and it needs more frames to handle it.
    pub(super) has_open_click: bool,
    pub(super) window_title: String,
    pub(super) window_chrome: oblikovati_gui::GuiWindowChrome,
    pub(super) normal_debug: bool,
    pub(super) mesh_colors: (bool, bool),
    pub(super) want_text_input: bool,
    /// The frame in which the user pressed a text field; the field takes the keys some frames later.
    pub(super) text_press: Option<u64>,
    /// The Command Window already has the character of the last key.
    pub(super) line_has_text: bool,
    /// The user does not want the editor for each new dimension.
    pub(super) places_dimension_only: bool,
    /// Dynamic dimension input fields are enabled while sketching in 3D.
    pub(super) spatial_dynamic_dimension: bool,
    pub(super) spatial_tools: super::sketch3d_panels::dynamic::SpatialToolState,
    pub(super) placement_guides: super::placement_guides::PlacementGuides,
    pub(super) popup_open: bool,
    /// The item that the last click in the model found, and the pixel of the click.
    pub(super) last_model_pick: Option<(String, [i32; 2])>,
    /// A chosen row of the browser follows the arrow keys.
    pub(super) browser_has_arrows: bool,
    pub(super) frames_rendered: u64,
    pub(super) exit_requested: bool,
    pub(super) auto_update_check: bool,
    pub(super) startup_update_checked: bool,
    pub(super) shown_sheets: super::shown_sheets::ShownSheets,
    pub(super) templates: super::template_catalog::TemplateCatalog,
    pub(super) accessible_widgets: Vec<oblikovati_gui::GuiAccessibleWidget>,
    pub(super) close_prompt: Option<oblikovati_gui::GuiClosePrompt>,
    pub(super) sketch3d_selector_explicit: bool,
    /// The user selected a field of a work feature panel, thus an item goes there when it can.
    pub(super) datum_field_chosen: bool,
    /// The coordinate system of the last equation curve in this session.
    pub(super) equation_system: Option<String>,
    /// The running relation command of the 3D sketch.
    pub(super) spatial_relation: Option<shell_actions::spatial_relations::SpatialRelationTool>,
    /// The running Trim or Extend command of the 3D sketch.
    pub(super) spatial_edit: Option<shell_actions::spatial_edit::SpatialEditTool>,
    pub(super) spatial_marks: shell_actions::spatial_marks::SpatialMarks,
    pub(super) created_marks: shell_actions::created_marks::CreatedMarks,
    /// The applied look of the combs, while the Curvature Settings window is open.
    pub(super) curvature_settings: Option<oblikovati_command_core::CurvatureCombLook>,
    /// The tension in the open Spline Tension window.
    pub(super) spline_tension: Option<u8>,
    /// The document whose user must answer the instructions of Close Loop.
    pub(super) close_loop_notice: Option<oblikovati_foundation::DocumentId>,
    pub(super) sketch_doctor: Option<shell_actions::sketch_doctor::SketchDoctor>,
    /// The open sketch, while Hide Others hides everything around it.
    pub(super) only_sketch: Option<edited_sketch::EditedSketch>,
    pub(super) spatial_pick: Option<shell_actions::spatial_pick_cue::SpatialPick>,
    pub(super) prompt_prefs_path: Option<std::path::PathBuf>,
    /// The window has a renderer that can draw a picture of the model.
    pub(super) takes_pictures: bool,
    pub(super) picture_requests: Vec<shell_actions::pictures::ModelPicture>,
    /// The pictures of the view that the native window must write.
    pub(super) window_images: Vec<shell_actions::file_tools::window_image::WindowImage>,
    pub(super) studio_tools: shell_actions::studio_tools::StudioTools,
    /// The last answers of File New.
    pub(super) new_file: shell_actions::file_tools::new_file::NewFileOptions,
    pub(super) theme_files: Option<super::theme_files::ThemeFiles>,
    pub(super) prompt_preferences: oblikovati_foundation::PromptPreferences,
    pub(super) edited_sketch: Option<edited_sketch::EditedSketch>,
    pub(super) last_command: super::command_start::LastCommand,
    pub(super) settings: super::shell_panel_apply::SettingsWindow,
    /// The last number in the name of a new document, for each first part of a name.
    pub(super) used_name_numbers: std::collections::BTreeMap<&'static str, u32>,
    /// The sketches that the user left with Finish Sketch, for Undo and Redo.
    pub(super) finished_sketches: Vec<super::finish_history::FinishStep>,
    /// The window that was in front at the last look, to see a change of it.
    pub(super) front_window: Option<u64>,
    /// The sketch edits of the windows that are not in front.
    pub(super) parked_sketches: std::collections::BTreeMap<u64, edited_sketch::EditedSketch>,
    /// The drawings that hold the updates of their views.
    pub(super) deferred_drawings: std::collections::BTreeSet<u64>,
    /// The document windows that share the document area with the one in front.
    pub(super) tiled_windows: super::window_tiles::TiledWindows,
    /// The user edits a 2D sketch of the active document.
    pub(super) in_sketch: bool,
    /// The user is inside the contextual Freeform editing environment.
    pub(super) in_freeform: bool,
    /// Display toggles shown on the contextual Freeform ribbon.
    pub(super) freeform_display: oblikovati_gui::GuiFreeformDisplay,
    /// The previewed input of the open Freeform panel.
    pub(super) freeform_preview: super::freeform_interaction::preview::FreeformPreviewState,
    /// Pre-selected entity references captured from `model.select` before a Freeform panel opens.
    pub(super) pending_freeform_refs: Vec<String>,
    /// The document of the Freeform panel that took these refs. They end with their panel.
    pub(super) freeform_refs_document: Option<oblikovati_foundation::DocumentId>,
    /// The user is inside the contextual Shape Generator (Analysis) environment.
    pub(super) in_shape_generator: bool,
    /// Whether the Shape Generator triangular mesh overlay is toggled on.
    pub(super) shape_generator_mesh_view: bool,
    /// Per-document Shape Generator study items, readiness state, and results (#4432).
    pub(super) analysis_study: super::analysis_study::AnalysisStudyState,
    /// The environment that the open sketch gave to the workspace.
    pub(super) sketch_environment: oblikovati_api::types::Environment,
    pub(super) shown_once_prompts:
        std::collections::BTreeSet<oblikovati_foundation::ApplicationPrompt>,
    pub(super) precise_triad: super::precise_triad::PreciseTriad,
    pub(super) sketch_input: sketch_tool_input::SketchToolInput,
    pub(super) transform: super::sketch_transform_session::TransformSession,
    pub(super) blocks: super::sketch_blocks::SketchBlockSession,
    pub(super) images: super::sketch_images::SketchImageSession,
    pub(super) image_links: super::image_links::ImageLinkSession,
    pub(super) sketch_import: super::sketch_import::SketchImportSession,
    pub(super) curve_format: super::shell_actions::CurveFormatSession,
    pub(super) sketch_preview: sketch_preview::SketchPreviewState,
    pub(super) feature_preview: super::feature_preview::FeaturePreviewState,
    /// Part feature panel deferred while the user creates an initial 2D sketch on a chosen plane (#4432).
    pub(super) pending_part_panel: Option<oblikovati_gui::PartPanelKind>,
    /// Box, Cylinder, Sphere, or Torus while it waits for a plane or for the points of its shape.
    pub(super) primitive: Option<super::shape_primitives::PrimitiveCommand>,
    pub(super) edge_clicks: super::edge_groups::EdgeClicks,
    pub(super) face_clicks: super::edge_groups::EdgeClicks,
    pub(super) section_view: oblikovati_gui::GuiSectionViewState,
    pub(super) section_planes: [section_view_planes::SectionPlaneDraft; 2],
    pub(super) component_creation: super::component_creation::ComponentCreation,
    pub(super) component_properties: Option<super::component_properties::OpenComponent>,
    pub(super) appearance: super::appearance_windows::AppearanceSession,
    pub(super) material_editor: Option<shell_actions::material_editor::OpenMaterial>,
    pub(super) state_table: Option<shell_actions::model_state_table::OpenStateTable>,
    /// The dimension whose Properties window is open.
    pub(super) dimension_properties: Option<oblikovati_gui::GuiDimensionProperties>,
    pub(super) relationship: Option<super::relationships::RelationshipWindow>,
    pub(super) motion: super::relationships::Motion,
    /// The user cleared Automatic Playing in this session.
    pub(super) plays_joints_by_hand: bool,
    /// The user expanded Place/Edit Constraint in this session.
    pub(super) constraint_expanded: bool,
    pub(super) analysis: Option<super::relationships::ConflictAnalysis>,
    /// Last active surface diagnostic shading mode remembered across View.Analysis off/on toggles.
    pub(super) last_analysis_mode: Option<String>,
    /// The last center of gravity that the user asked for.
    pub(super) center_of_gravity: Option<shell_actions::CenterOfGravity>,
    /// Whether the Center of Gravity triad overlay is currently visible.
    pub(super) cog_visible: bool,
    /// Projects loaded at startup so the Projects dialog lists both active and inactive entries.
    pub(super) known_projects: Vec<oblikovati_gui::GuiProject>,
    pub(super) project_reply: oblikovati_gui::GuiProjectReply,
    pub(super) bill: Option<super::bill_window::BillWindow>,
    pub(super) pattern: Option<super::component_pattern::PatternWindow>,
    pub(super) pointed: super::pointed_component::PointedComponent,
    pub(super) copies: Option<super::component_copies::CopyWindow>,
    pub(super) simplify: Option<super::assembly_simplify::SimplifyWindow>,
    pub(super) simplify_memory: super::assembly_simplify::SimplifyMemory,
    /// The last choice of Ground New Components in this session.
    pub(super) grounds_copies: bool,
    pub(super) free_move: Option<super::free_move::FreeMove>,
    pub(super) placement: shell_actions::place_component::Placement,
    pub(super) select_other: shell_actions::assembly_menu::SelectOther,
    pub(super) waiting_suppression: Option<shell_actions::components::WaitingSuppression>,
    pub(super) sheet_notice: Option<oblikovati_gui::GuiSheetNotice>,
    /// The profile that the open panel took without a click.
    pub(super) own_profile: Option<String>,
    pub(super) image_view: Option<oblikovati_gui::GuiImageView>,
    /// The pixels of the file for the channel buttons of `image_view`.
    pub(super) shown_picture: Option<shell_actions::file_tools::show_image::PicturePixels>,
    pub(super) constraint_dialog: Option<oblikovati_gui::GuiConstraintDialogState>,
    pub(super) sketch_move: Option<oblikovati_gui::GuiSketchMoveStatus>,
    pub(super) sketch_move_picked: Vec<u64>,
    pub(super) sketch_move_base: Option<[f64; 2]>,
    pub(super) sketch_move_approved_geom: bool,
    /// The user answered No for this move.
    pub(super) sketch_move_declined_geom: bool,
    /// The relations that the approved move removes. Their marks go away before the user gives the
    /// end point (fix-09).
    pub(super) sketch_move_released: Vec<u64>,
    /// The settings of the last Move session.
    pub(super) sketch_move_settings: Option<oblikovati_gui::GuiSketchMoveStatus>,
    pub(super) pick: viewport_pick::ViewportPickState,
    /// Corners of the shown scene; a read of all triangles in each frame is too slow.
    pub(super) scene_bounds: Option<[[f64; 3]; 2]>,
    pub(super) work_overlay: work_overlay::WorkOverlayState,
    pub(super) datum_preview: super::datum_preview::DatumPreviewState,
    pub(super) grounded_triad: super::grounded_triad::GroundedTriad,
    pub(super) sketch_frame: super::sketch_frame_tool::SketchFrameTool,
    pub(super) sketch_grid: Option<(super::sketch_grid::GridKey, bool)>,
    pub(super) sampled_curves: super::curve_overlay::SampledCurves,
    pub(super) view_mirror: super::view_mirror::ViewMirrorState,
    pub(super) blend_points: super::blend_points::BlendPointTool,
    pub(super) blend_drags: super::blend_drags::BlendDrags,
    /// The edge that the user drags in Crease Edges.
    pub(super) crease_drag: Option<super::freeform_commands::crease_drag::CreaseDrag>,
    pub(super) keypoint_drags: super::keypoint_drags::KeypointDrags,
    pub(super) continuity_badges: super::continuity_badges::ContinuityBadges,
    pub(super) locators: super::locators::Locators,
    pub(super) direct_body_pick: super::direct_body_tools::DirectBodyPick,
    pub(super) curve_tools: super::direct_body_tools::curve_tools::CurveTools,
    /// The document of the running Query Edit tool.
    pub(super) query_edit: Option<DocumentId>,
    /// The input curves of the feature that Query Edit opened.
    pub(super) query_inputs: Vec<Vec<[f64; 3]>>,
    pub(super) cv_moves: super::direct_body_tools::cv_moves::CvMoves,
    pub(super) cv_transform: super::direct_body_tools::cv_transform::CvTransform,
    pub(super) object_move: super::direct_body_tools::object_move::ObjectMove,
    pub(super) construction_tool: super::direct_body_tools::construction_tools::ConstructionTool,
    pub(super) shown_names: super::direct_body_tools::construction_tools::names::ShownNames,
    pub(super) construction_vector:
        super::direct_body_tools::construction_vector::ConstructionVector,
    pub(super) retained_vector: super::view_projection::RetainedVector,
    pub(super) object_pivot: super::direct_body_tools::object_pivot::ObjectPivotTool,
    pub(super) dynamic_sections: super::dynamic_section::DynamicSections,
    pub(super) cross_sections: super::dynamic_section::CrossSections,
    pub(super) object_looks: super::object_looks::ObjectLooks,
    pub(super) pick_tools: super::pick_tools::PickTools,
    pub(super) view_tools: super::view_tools::ViewTools,
    pub(super) construction_plane: super::construction_plane::ConstructionPlane,
    pub(super) outlines: selection_presentation::ItemOutlines,
    pub(super) client_graphics: client_graphics::ClientGraphicsState,
    pub(super) point_clouds: super::point_clouds::DrawnPointClouds,
    pub(super) body_measurement: Option<shell_actions::properties::BodyMeasurement>,
    pub(super) selection: model_selection::ModelSelection,
    pub(super) navigation: navigation::ViewNavigation,
    pub(super) sketches: sketch_overlay::SketchOverlayState,
    pub(super) waiting_files: super::document_loading::WaitingFiles,
    pub(super) marks: sketch_marks::SketchMarkState,
    /// Projected 2D sketch entity awaiting a replacement reference in `Sketch.ReplaceReference`.
    pub(super) replace_projection_target: Option<u64>,
    pub(super) sketch_pick: Option<super::sketch_pick_cue::SketchPick>,
    /// Document state when `Sketch.Point` started; used to emit a pick cue only if a point was placed.
    pub(super) point_tool_start_generation: Option<(oblikovati_foundation::DocumentId, u64)>,
    /// The report of the running Measure command.
    pub(super) measure_rows: Vec<String>,
    /// The open window of Subdiv Check Model.
    pub(super) subdiv_check: Option<super::freeform_commands::subdiv_check::SubdivCheckWindow>,
    pub(super) model_measure: Option<shell_actions::model_measure::ModelMeasure>,
    pub(super) dimension_value_request: Option<oblikovati_gui::GuiDimensionValueRequest>,
    /// True after a dimension edit value completes (accepted or refused) while General Dimension
    /// is active; the next Escape keeps General Dimension at its geometry-selection prompt.
    pub(super) dimension_edit_stage: bool,
    pub(super) viewport_menu: marking_menu::ViewportMenuState,
    pub(super) annotations: Vec<oblikovati_command_core::SketchAnnotation>,
    pub(super) hidden_dimensions: document_projection::dimension_visibility::HiddenDimensions,
    pub(super) feature_dimensions: Option<shell_actions::feature_dimensions::FeatureDimensions>,
    pub(super) dimension_pick: Option<super::dimension_pick::DimensionPick>,
    pub(super) sheet_tool: shell_actions::sheet_tools::SheetToolState,
    pub(super) text_session: Option<shell_actions::sheet_tools::text_editor::TextSession>,
    pub(super) sketch_text: shell_actions::sketch_text::SketchTextState,
    pub(super) drawing_prompt: super::drawing_prompts::DrawingPromptState,
    pub(super) layout_question: Option<super::layout_component::LayoutQuestion>,
    /// The file dialog is open for a document that gives its parameters.
    pub(super) chooses_link_source: bool,
    pub(super) projection: document_projection::DocumentProjection,
    pub(super) named_picks: super::pick_names::NamedPicks,
    pub(super) point_chooser: super::part_panels::PointChooser,
    pub(super) continuous_picks: super::continuous_picks::ContinuousPicks,
    pub(super) theme: Option<oblikovati_gui::GuiThemeState>,
    pub(super) theme_revision: Option<u64>,
    pub(super) pick_filter: super::pick_filter::PickFilter,
    /// The title bar shows Restore in place of Maximize.
    pub(super) window_maximized: bool,
    pub(super) recent: super::recent_documents::RecentFiles,
    pub(super) panel_presets: oblikovati_gui::declarative::panel_presets::PanelPresets,
    pub(super) clean_up: super::shell_actions::clean_up::CleanUpChoice,
    pub(super) shader_folders: super::shell_actions::studio_tools::ShaderFolders,
    pub(super) checkpoints: super::shell_actions::file_tools::checkpoints::CheckpointOptions,
    /// The graphics card that draws the view, with its driver.
    pub(super) graphics: super::shell_actions::file_tools::system_report::GraphicsAdapter,
    pub(super) layer_bar: super::shell_actions::layer_tools::LayerBar,
    pub(super) set_lister: super::shell_actions::selection_sets::SetLister,
    pub(super) opener: Box<dyn super::desktop_open::DesktopOpener>,
    /// The add-in panels that the window shows.
    pub(super) addin_panels: oblikovati_workspace::AddInPanelRevision,
    /// The mini-toolbars that follow a point of the model, with that point.
    pub(super) toolbar_anchors: Vec<(String, [f64; 3])>,
    /// The arrows of the distances of the open panel.
    pub(super) distance_handles: super::distance_handles::DistanceHandles,
    /// The places where Split divides or divided a curve.
    pub(super) split_marks: super::split_marks::SplitMarks,
    /// The last pointer of the gizmo that the user drags.
    pub(super) gizmo_pointer: Option<oblikovati_api::wire::DragContext>,
    /// What the Open dialog asked about a closed file.
    pub(super) inspected_file: Option<oblikovati_gui::GuiInspectedFile>,
    pub(super) background_refusal: Option<String>,
    pub(super) parameter_rows_key: Option<(DocumentId, u64, u64)>,
    pub(super) options: super::application_options::SeenOptions,
    /// Number of wire calls; each call can change the document.
    pub(super) wire_calls: u64,
}

impl RuntimeFrameState {
    /// End the tools that work in the view without a panel, because a new command starts.
    pub(super) fn end_canvas_tools(&mut self) {
        self.sheet_tool.end();
        self.images = Default::default();
        self.spatial_relation = None;
        self.spatial_edit = None;
        self.spatial_marks.end_choice();
        self.sketch3d_selector_explicit = false;
        self.datum_field_chosen = false;
    }

    /// End the tools that take the pointer in the view.
    pub(super) fn end_pointer_tools(&mut self) {
        self.pick_tools.stop();
        self.view_tools.stop();
        self.construction_plane.stop();
        self.direct_body_pick.stop();
        self.curve_tools.stop();
        self.query_edit = None;
        self.cv_moves.stop();
        self.cv_transform.stop();
        self.object_move.stop();
        self.object_pivot.stop();
        self.construction_vector.stop();
        self.construction_tool.stop();
        self.keypoint_drags.stop();
    }

    pub(super) fn from_env() -> Self {
        let auto_update_check = std::env::var("OBLIKOVATI_DISABLE_AUTO_UPDATE")
            .map(|v| v != "1")
            .unwrap_or(true);
        Self {
            scene_dirty: true,
            camera_dirty: true,
            window_title: "Oblikovati".into(),
            auto_update_check,
            spatial_dynamic_dimension: true,
            ..Self::default()
        }
    }
}
