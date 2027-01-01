// SPDX-License-Identifier: GPL-2.0-only
//! Snapshot of command availability and validation.
use super::*;
use crate::declarative::view_models::drawing::GuiDrawingDocument;
pub use methods::{GuiAuthoringContext, GuiFreeformDisplay, GuiWindowChrome};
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
    pub marking_menus: Option<std::sync::Arc<oblikovati_command_core::MarkingMenus>>,
    /// Render sketch marking commands as a classic linear menu.
    pub sketch_classic_menu: bool,
    /// Saved presentation of canvas marking-menu commands.
    pub marking_menu_display: oblikovati_command_core::MarkingMenuDisplay,
    /// The owner's effective shortcut state for a customization draft.
    pub keymap: Option<std::sync::Arc<oblikovati_command_core::Keymap>>,
    /// Pointer coordinates in the current document’s displayed length unit.
    pub viewport_coordinates: Option<[f64; 2]>,
    /// The sizes at the pointer that the active drawing tool gives to the status line.
    pub sketch_sizes: Option<String>,
    /// Camera magnification as a percentage of the default camera scale.
    pub viewport_zoom_percent: Option<u64>,
    pub document_units: Option<oblikovati_api::wire::DocumentUnitsInfo>,
    pub ui_scale: Option<oblikovati_command_core::UiScaleOptions>,
    pub dimension_labels: Vec<crate::GuiDimensionLabel>,
    pub sketch_selection: oblikovati_command_core::ViewportSketchSelection,
    /// Selected sketch dimensional constraints `(sketch_id, constraint_id)` for highlight and menus.
    pub selected_sketch_dimensions: Vec<(u64, u64)>,
    /// Effective sketch authoring settings for the active document.
    pub document_sketch_settings: Option<oblikovati_api::types::SketchSettings>,
    /// Applied scope for the active sketch session, if available.
    pub sketch_inference_scope: Option<oblikovati_api::wire::SketchInferenceScopeView>,
    /// The pixel of the click that selected a face; the face label and the toolbar are beside it.
    pub face_toolbar_anchor: Option<[i32; 2]>,
    /// The clicked point or curve of a 3D sketch that is not open.
    pub sketch_item_place: Option<GuiSketchItemPlace>,
    /// The host provides the rectangular sketch-pattern command.
    pub sketch_pattern_available: bool,
    /// The circle command that the user started last; the Circle button starts it again.
    pub last_circle_tool: Option<crate::GuiSketchTool>,
    pub active_sketch: Option<oblikovati_foundation::DocumentSketchId>,
    /// The current sketch plane, used for the inclined-view hint of the status bar.
    pub active_sketch_plane: Option<oblikovati_viewport::ViewportPlaneFrame>,
    pub color_scheme: Option<crate::GuiColorSchemeState>,
    pub theme: Option<crate::GuiThemeState>,
    pub browser: Option<crate::GuiModelBrowser>,
    /// Exact keys of all selected bodies, in selection order.
    pub selected_body_keys: Vec<String>,
    /// Number of selected faces of the active document.
    pub selected_face_count: usize,
    pub documents: Vec<oblikovati_api::wire::DocumentInfo>,
    /// Active model-state names, keyed by document identity.
    pub document_model_states: std::collections::BTreeMap<u64, String>,
    pub document_storage: std::collections::BTreeMap<u64, GuiDocumentStorage>,
    /// Current drawing recipes, including drawings in detached windows.
    pub drawing_documents: std::collections::BTreeMap<u64, GuiDrawingDocument>,
    /// The sheets that a window shows: of the active drawing and of each drawing in its own window.
    pub drawing_sheets: std::collections::BTreeMap<u64, crate::GuiDrawingSheet>,
    /// The drawing in front keeps its views as they are when its models change.
    pub drawing_updates_deferred: bool,
    pub prompts: oblikovati_command_core::PromptPreferences,
    pub projects: Vec<GuiProject>,
    pub project_reply: crate::GuiProjectReply,
    /// Native template files in the selected project, if it supplies a catalog.
    pub project_templates: std::sync::Arc<[crate::GuiProjectTemplate]>,
    /// Changes when the active project's catalog is rebuilt.
    pub project_template_revision: u64,
    pub project_template_issue: Option<String>,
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
    pub authoring: GuiAuthoringContext,
    /// Live Freeform display toggle states shown on the contextual Freeform ribbon.
    pub freeform_display: GuiFreeformDisplay,
    /// Whether the Shape Generator triangular mesh overlay is toggled on.
    pub shape_generator_mesh_view: bool,
    pub undo_label: Option<String>,
    pub redo_label: Option<String>,
    /// Every step that can be undone, oldest first.
    pub undo_labels: Vec<String>,
    pub transaction_open: bool,
    /// Where Return can go from a component that is edited in its assembly.
    pub in_place_returns: crate::declarative::GuiInPlaceReturns,
    /// The Create In-Place Component window is open.
    pub component_creation: Option<crate::GuiComponentCreation>,
    /// The component whose Properties window is open.
    pub component_properties: Option<crate::GuiComponentProperties>,
    /// The Style and Standard Editor of the drawing in front is open.
    pub style_editor: Option<crate::GuiStyleEditor>,
    /// The Table Editor of a general table of the sheet is open.
    pub table_editor: Option<crate::GuiTableEditor>,
    /// The Table panel waits for a source file; the folder is where the window starts.
    pub table_source_folder: Option<String>,
    /// The sketch dimension whose Properties window is open.
    pub dimension_properties: Option<crate::GuiDimensionProperties>,
    /// Place Constraint or Edit Constraint, or its warning, is open.
    pub relationship_window: Option<crate::GuiRelationshipWindow>,
    /// The Appearance Browser, the Appearance Editor, or its Texture Editor is open.
    pub appearance: Option<std::sync::Arc<crate::GuiAppearanceWindows>>,
    /// The Material Editor is open.
    pub material_editor: Option<std::sync::Arc<crate::GuiMaterialEditor>>,
    /// The Drive or the Modify window of a relationship is open.
    pub motion_window: Option<crate::GuiMotionWindow>,
    /// Relationship Conflict Analysis is open.
    pub conflict_analysis: Option<crate::GuiConflictAnalysis>,
    /// Bill of Materials is open.
    pub bill_window: Option<crate::GuiBillWindow>,
    /// Pattern Component or Edit Component Pattern is open.
    pub pattern_window: Option<crate::GuiPatternWindow>,
    /// The open Copy Components or Mirror Components window.
    pub copy_window: Option<crate::GuiCopyWindow>,
    /// Simplify is open for an assembly.
    pub simplify_window: Option<crate::GuiSimplifyWindow>,
    /// The message that Simplify needs a saved assembly is open.
    pub simplify_needs_file: bool,
    /// The notice before a component is suppressed or comes back is open.
    pub suppression_notice: bool,
    /// The instructions of Close Loop wait for an answer.
    pub close_loop_notice: bool,
    /// The open window of Sketch Doctor.
    pub sketch_doctor: Option<crate::GuiSketchDoctor>,
    /// Hide Others hides everything around the open sketch.
    pub only_sketch_shown: bool,
    /// A message about the sheet that the user must confirm.
    pub sheet_notice: Option<crate::GuiSheetNotice>,
    /// The picture in the open window of Show Image.
    pub image_view: Option<crate::GuiImageView>,
    /// The Place Component window is open.
    pub choosing_component: bool,
    /// Components below the last click, for Select Other.
    pub select_other: Option<crate::GuiPartSelectOther>,
    /// The next drag in the viewport moves a component.
    pub free_move_active: bool,
    /// The owner has a certified extrusion service.
    pub extrude_available: bool,
    /// The Dimension tool runs: one click on a label opens its value.
    pub dimension_tool_active: bool,
    /// The new dimension whose value the user can type now.
    pub dimension_value_request: Option<crate::GuiDimensionValueRequest>,
    /// The edited sketch's remaining freedom; `None` outside a sketch.
    pub dimensions_needed: Option<usize>,
    /// The items at the place of the last click in a sketch.
    pub sketch_pick_cue: Option<crate::GuiSketchPickCue>,
    /// The window that the user drags around sketch entities now.
    pub selection_window: Option<crate::GuiSelectionWindow>,
    /// The free line around the items to pick, in window pixels; empty when the user draws none.
    pub selection_lasso: Vec<[i32; 2]>,
    /// The start of the typed positions, while a sketch tool can take one.
    pub sketch_triad: Option<crate::GuiSketchTriad>,
    /// The toolbar and the triad of 3D Transform.
    pub spatial_transform:
        Option<crate::declarative::sketch3d_panels::transform_bar::GuiTransformBar>,
    /// The report of the running Measure command.
    pub measure_panel: Option<crate::GuiMeasurePanel>,
    /// The fields and the results of Subdiv Check Model, as long as its window is open.
    pub subdiv_check: Option<oblikovati_command_core::PropertyPanelSpec>,
    /// Projected by the frame, which owns the camera.
    pub constraint_glyphs: Vec<crate::GuiConstraintGlyph>,
    /// Whether the edited sketch currently shows degrees-of-freedom indicators.
    pub degrees_of_freedom_shown: bool,
    /// Freedom marks of the open sketch in window pixels.
    pub freedom_marks: Vec<crate::GuiFreedomMark>,
    /// The context menu rows of the add-ins, each with the kind of its browser node.
    pub addin_menu_rows: Vec<(String, oblikovati_api::wire::ContextMenuItemSpec)>,
    /// The lines of the add-in gizmos: window pixels, a color, and a name at the first pixel.
    pub gizmo_lines: Vec<(Vec<[i32; 2]>, [f32; 4], String)>,
    /// As `gizmo_lines`, and each name has a background, because it can be on a surface of any color.
    pub backed_labels: Vec<(Vec<[i32; 2]>, [f32; 4], String)>,
    /// The running command of the drawing in front.
    pub sheet_tool: crate::GuiSheetTool,
    /// The view that the user selected on the sheet in front.
    pub selected_sheet_view: Option<String>,
    /// A question about a drawing command that waits for its answer.
    pub drawing_prompt: Option<crate::GuiDrawingPrompt>,
    /// The text of a note or of a caption that the user edits.
    pub text_editor: Option<crate::GuiTextEditor>,
    /// The table of the model states of the part in front, with the last check of an edited table.
    pub model_state_table: Option<std::sync::Arc<crate::GuiModelStateTable>>,
    /// The format of that text when it is a text of a sketch; a note has none.
    pub sketch_text: Option<crate::GuiSketchTextControls>,
    /// The file of the component for a drawing layout, while its dialog is open.
    pub layout_component: Option<String>,
    /// The panel of a base view or the dialog of a layout waits for the file of a model.
    pub chooses_model_file: bool,
    pub section_view: crate::GuiSectionViewState,
    /// The Create Constraint notice that the host wants to show.
    pub constraint_dialog: Option<crate::GuiConstraintDialogState>,
    /// The sketch tools change the geometry of a block, until the user finishes it.
    pub edits_sketch_block: bool,
    /// The types of relation marks that the open Constraint Visibility dialog changes.
    pub constraint_filters: Option<crate::GuiConstraintFilters>,
    /// The applied look of the curvature combs, while the Curvature Settings window is open.
    pub curvature_settings: Option<oblikovati_command_core::CurvatureCombLook>,
    /// The Geometry Format window, while it is open.
    pub curve_format: Option<crate::GuiCurveFormatWindow>,
    /// The Geometry-Text window, while it is open.
    pub path_text: Option<crate::GuiPathTextWindow>,
    /// The open window of the sketch images.
    pub sketch_image_window: Option<crate::GuiSketchImageWindow>,
    /// The open window of Import Points or Import AutoCAD drawing.
    pub sketch_import_window: Option<crate::GuiSketchImportWindow>,
    /// The accepted tension of the selected spline, while the Spline Tension window is open.
    pub spline_tension: Option<u8>,
    /// The menu of the right mouse button in the viewport.
    pub viewport_menu: Option<crate::GuiViewportMenu>,
    pub sketch_move: Option<crate::GuiSketchMoveStatus>,
    /// The relation that the active tool adds; the cursor shows its mark.
    pub active_sketch_constraint: Option<crate::GuiSketchConstraint>,
    /// New points are center points.
    pub center_point_format: bool,
    pub sketch_options: Option<oblikovati_command_core::SketchApplicationOptions>,
    pub part_options: Option<oblikovati_command_core::PartApplicationOptions>,
    /// A sketch is open with no command running: the canvas offers its own menu.
    pub sketch_at_ready: bool,
    /// Whether all 2D sketch constraint glyphs are currently shown (F8 / Show Constraints).
    pub sketch_constraints_shown: bool,
    /// The host can take a picture of a document and keep it in the file.
    pub document_pictures_available: bool,
    /// The categories that the window shows; `None` before the host reports them.
    pub object_visibility: Option<oblikovati_api::wire::ObjectVisibilityView>,
    /// Whether surface analysis display (e.g. Zebra) is currently shown on the active part.
    pub analysis_visible: bool,
    pub origin_planes: Vec<crate::GuiOriginPlane>,
    pub origin_visibility: oblikovati_command_core::OriginVisibility,
    /// Top left pixel of the box around the selected items; the toolbar is above it.
    pub selection_corner: Option<[i32; 2]>,
    pub origin_axes: Vec<crate::GuiOriginAxis>,
    pub origin_center: Option<[i32; 2]>,
    /// What the owner read from the file an Open dialog has selected.
    pub inspected_file: Option<crate::GuiInspectedFile>,
    /// A face of the model is chosen in the view.
    pub model_face_chosen: bool,
    /// Something is picked that Copy can put on the clipboard.
    pub can_copy: bool,
    /// Current exact solid edge selection count.
    pub selected_edge_count: usize,
    /// Generation of the active document for generation-scoped feature drafts.
    pub document_generation: Option<u64>,
    /// The selected work plane or face has a current planar frame.
    pub look_at_available: bool,
    /// A selected model entity can define an orientation pivot.
    pub orientation_selection_available: bool,
    /// The saved orientation control selection pivot preference.
    pub orientation_selection_locked: bool,
    /// How the view looks at the model, for the orientation control.
    pub view_axes: Option<crate::GuiViewAxes>,
    pub document_windows: Vec<crate::GuiDocumentWindow>,
    /// The views that have a name of their own, such as Top, by the identity of their window.
    pub window_views: std::collections::BTreeMap<u64, String>,
    pub active_window: Option<u64>,
    pub recent_documents: Vec<crate::GuiRecentDocument>,
    pub sketch_delete_available: bool,
    pub sketch_format_available: bool,
    pub sketch_formats: oblikovati_api::types::SketchFormatModes,
    pub active_spatial_sketch: Option<oblikovati_foundation::DocumentSketchId>,
    /// The file that the host reads after this frame.
    pub document_loading: Option<crate::GuiDocumentLoadingState>,
}
#[path = "state_methods.rs"]
mod methods;
