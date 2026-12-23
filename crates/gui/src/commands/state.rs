// SPDX-License-Identifier: GPL-2.0-only
//! Snapshot of command availability and validation.
use super::*;
use crate::declarative::view_models::drawing::GuiDrawingDocument;
pub use methods::{GuiAuthoringContext, GuiWindowChrome};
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
    pub marking_menus: Option<oblikovati_command_core::MarkingMenus>,
    /// Render sketch marking commands as a classic linear menu.
    pub sketch_classic_menu: bool,
    /// Saved presentation of canvas marking-menu commands.
    pub marking_menu_display: oblikovati_command_core::MarkingMenuDisplay,
    /// The owner's effective shortcut state for a customization draft.
    pub keymap: Option<oblikovati_command_core::Keymap>,
    /// Pointer coordinates in the current document’s displayed length unit.
    pub viewport_coordinates: Option<[f64; 2]>,
    /// Camera magnification as a percentage of the default camera scale.
    pub viewport_zoom_percent: Option<u64>,
    pub document_units: Option<oblikovati_api::wire::DocumentUnitsInfo>,
    pub ui_scale: Option<oblikovati_command_core::UiScaleOptions>,
    pub dimension_labels: Vec<crate::GuiDimensionLabel>,
    pub dimension_draft: Option<crate::GuiDimensionDraft>,
    pub sketch_selection: oblikovati_command_core::ViewportSketchSelection,
    /// Selected sketch dimensional constraints `(sketch_id, constraint_id)` for highlight and menus.
    pub selected_sketch_dimensions: Vec<(u64, u64)>,
    /// Effective sketch authoring settings for the active document.
    pub document_sketch_settings: Option<oblikovati_api::types::SketchSettings>,
    /// Applied scope for the active sketch session, if available.
    pub sketch_inference_scope: Option<oblikovati_api::wire::SketchInferenceScopeView>,
    /// Transient type cue for a checked canvas pick.
    pub sketch_pick_cue: Option<crate::GuiSketchPickCue>,
    /// Transient type cue for a checked model face pick.
    pub model_pick_cue: Option<crate::GuiModelPickCue>,
    /// The picked point remains the toolbar anchor until the selected face changes.
    pub face_toolbar_anchor: Option<crate::GuiModelPickCue>,
    /// The host provides the rectangular sketch-pattern command.
    pub sketch_pattern_available: bool,
    pub active_sketch: Option<oblikovati_foundation::DocumentSketchId>,
    /// The current sketch plane, used to project display-only axes.
    pub active_sketch_plane: Option<oblikovati_viewport::ViewportPlaneFrame>,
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
    /// Number of selected faces of the active document.
    pub selected_face_count: usize,
    pub documents: Vec<oblikovati_api::wire::DocumentInfo>,
    /// Active model-state names, keyed by document identity.
    pub document_model_states: std::collections::BTreeMap<u64, String>,
    pub document_storage: std::collections::BTreeMap<u64, GuiDocumentStorage>,
    /// Current drawing recipes, including drawings in detached windows.
    pub drawing_documents: std::collections::BTreeMap<u64, GuiDrawingDocument>,
    pub prompts: oblikovati_command_core::PromptPreferences,
    pub projects: Vec<GuiProject>,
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
    pub undo_label: Option<String>,
    pub redo_label: Option<String>,
    /// Every step that can be undone, oldest first.
    pub undo_labels: Vec<String>,
    pub transaction_open: bool,
    /// The owner has a certified extrusion service.
    pub extrude_available: bool,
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
    /// The edited sketch's remaining freedom; `None` outside a sketch.
    pub dimensions_needed: Option<usize>,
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
    pub section_view: crate::GuiSectionViewState,
    /// The Create Constraint notice that the host wants to show.
    pub constraint_dialog: Option<crate::GuiConstraintDialogState>,
    /// The menu of the right mouse button in the open sketch.
    pub sketch_context_menu: Option<crate::GuiSketchContextMenu>,
    pub sketch_move: Option<crate::GuiSketchMoveStatus>,
    pub active_sketch_constraint: Option<crate::GuiSketchConstraint>,
    pub sketch_ellipse_axis_preview: Option<[[i32; 2]; 2]>,
    /// New points are center points.
    pub center_point_format: bool,
    pub sketch_options: Option<oblikovati_command_core::SketchApplicationOptions>,
    pub part_options: Option<oblikovati_command_core::PartApplicationOptions>,
    /// A sketch is open with no command running: the canvas offers its own menu.
    pub sketch_at_ready: bool,
    /// Whether all 2D sketch constraint glyphs are currently shown (F8 / Show Constraints).
    pub sketch_constraints_shown: bool,
    /// Surrounding part bodies are temporarily hidden for the active sketch.
    pub sketch_isolated: bool,
    /// The host can take a picture of a document and keep it in the file.
    pub document_pictures_available: bool,
    /// The categories that the window shows; `None` before the host reports them.
    pub object_visibility: Option<oblikovati_api::wire::ObjectVisibilityView>,
    pub origin_planes: Vec<crate::GuiOriginPlane>,
    pub origin_visibility: oblikovati_command_core::OriginVisibility,
    /// The chosen browser row's outline in the view, in pixels: a solid's edges or a sketch.
    pub feature_edges: Vec<[[i32; 2]; 2]>,
    /// Projected display segments grouped by the selected exact edge.
    pub selected_edge_outlines: Vec<Vec<[[i32; 2]; 2]>>,
    pub origin_axes: Vec<crate::GuiOriginAxis>,
    pub origin_center: Option<[i32; 2]>,
    /// What the owner read from the file an Open dialog has selected.
    pub inspected_file: Option<crate::GuiInspectedFile>,
    /// A face of the model is chosen in the view.
    pub model_face_chosen: bool,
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
    pub active_window: Option<u64>,
    pub recent_documents: Vec<crate::GuiRecentDocument>,
    pub sketch_delete_available: bool,
    pub sketch_format_available: bool,
    pub sketch_formats: oblikovati_api::types::SketchFormatModes,
    pub active_spatial_sketch: Option<oblikovati_foundation::DocumentSketchId>,
    pub document_loading: Option<crate::GuiDocumentLoadingState>,
    pub command_bar: crate::GuiCommandBarState,
}
#[path = "state_methods.rs"]
mod methods;
