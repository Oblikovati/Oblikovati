// SPDX-License-Identifier: GPL-2.0-only
//! Shared Cucumber World and real Oblikovati Studio/Shell/Model helpers
//! for M49 Wave 11-D Studio Menu (Part 2) BDD scenarios (Refs #4260, #4261).

use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use cucumber::given;
use oblikovati_api::types::ProjectionTypeEnum;
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_gui::GuiAdvancedSurfacingAction;
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_model::named_view::NamedViewCamera;
use oblikovati_model::surfacing::ConstructionPlaneAid;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::diagnostics::DiagnosticShaderMode;
use oblikovati_model::surfacing::locators::{DeviationReport, SurfaceSectionSlice};
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_model::surfacing::studio::{
    EnvironmentLightRig, MaterialProperties, StudioMaterialPreset, StudioShellState,
};
use oblikovati_session::files::FileWorkspace;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[derive(Clone, Default)]
pub(super) struct MenuStudio2Wake;

impl DispatchWakeup for MenuStudio2Wake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

pub(super) type MenuStudioOwner = DesktopOwner<
    DesktopObservations,
    DesktopObservations,
    MemoryDocumentFiles,
    OwnerThreadGuids,
    DesktopObservations,
    MenuStudio2Wake,
>;

#[derive(Clone, Debug)]
pub(super) struct GpuAdapterInfo {
    pub name: String,
    pub driver: String,
    pub active: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum LightKind {
    Directional,
    Point,
    Spot,
}

#[derive(Clone, Debug)]
pub(super) struct SceneLight {
    pub kind: LightKind,
    pub intensity: f64,
    pub selected: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ShadingModel {
    Phong,
    Lambert,
}

#[derive(Clone, Debug)]
pub(super) struct SceneShader {
    pub name: String,
    pub shading_model: ShadingModel,
    pub props: MaterialProperties,
    pub texture_name: Option<String>,
    pub repeat_u: f64,
    pub repeat_v: f64,
    pub assigned_surfaces: BTreeSet<String>,
}

#[derive(Clone, Debug)]
pub(super) struct CanvasEntry {
    pub name: String,
    pub visible: bool,
    pub source_modified_after_import: bool,
}

#[derive(Clone, Debug)]
pub(super) struct SbdNode {
    pub name: String,
    pub parent: Option<String>,
    pub children: Vec<String>,
}

#[derive(Clone, Debug)]
pub(super) struct FloatingWindowState {
    pub x: i32,
    pub y: i32,
    pub monitor_connected: bool,
}

#[derive(Clone, Debug)]
pub(super) struct StudioVariant {
    pub name: String,
    pub hidden_objects: BTreeSet<String>,
    pub shading_preset: StudioMaterialPreset,
    pub referenced_surfaces: Vec<String>,
}

#[derive(Clone, Debug)]
pub(super) struct ReferencedFileState {
    pub revision: u32,
    pub disk_revision: u32,
    pub patch: NurbsSurfacePatch,
    pub disk_patch: NurbsSurfacePatch,
    pub local_shader_override: Option<String>,
}

#[derive(Clone, Debug)]
pub(super) struct ShelfItem {
    pub plugin_loaded: bool,
    pub greyed_out: bool,
    pub invoked_count: usize,
}

#[derive(cucumber::World)]
pub(super) struct MenuStudio2World {
    pub owner: MenuStudioOwner,
    pub _files: MemoryDocumentFiles,
    pub studio: StudioShellState,

    // Geometry & selection
    pub surfaces: BTreeMap<String, NurbsSurfacePatch>,
    pub curves: BTreeMap<String, NurbsCurve3D>,
    pub picked_surfaces: Vec<String>,
    pub picked_objects: BTreeSet<String>,
    pub prompt_message: Option<String>,
    pub warning_log: Vec<String>,

    // Util: System Diagnostics & Tool Resets
    pub gpu_adapters: Vec<GpuAdapterInfo>,
    pub diagnostics_report: Vec<String>,
    pub tool_options: BTreeMap<String, BTreeMap<String, f64>>,
    pub tool_defaults: BTreeMap<String, BTreeMap<String, f64>>,
    pub confirmation_dialog: Option<String>,

    // Vis: AO, Camera, Diagnostic Light/Shading, Environment, Hardware Shade, Hidden Line, VR
    pub ao_creases_luminance: f32,
    pub ao_open_luminance: f32,
    pub ao_stale: bool,
    pub camera: NamedViewCamera,
    pub camera_fov_before: f64,
    pub camera_focal_length_mm: f64,
    pub camera_horizontal_aov_deg: f64,
    pub diagnostic_light_dir: [f64; 3],
    pub reflection_before: Vec<f32>,
    pub reflection_after: Vec<f32>,
    pub curvature_colors: Vec<[f32; 4]>,
    pub visual_states: BTreeMap<u32, (DiagnosticShaderMode, Vec<String>)>,
    pub active_surface_diag: BTreeMap<String, DiagnosticShaderMode>,
    pub environments: BTreeMap<String, EnvironmentLightRig>,
    pub active_environment: String,
    pub hardware_shade_on: bool,
    pub light_source_mode: String,
    pub using_default_head_light: bool,
    pub hidden_line_on: bool,
    pub hidden_line_occluded_edges_drawn: bool,
    pub vr_headset_connected: bool,
    pub vr_active: bool,

    // Vis: Shaders, Color Editor, Lights, Library, Texture
    pub shaders: BTreeMap<String, SceneShader>,
    pub active_shader: Option<String>,
    pub color_editor_original: Option<[f32; 3]>,
    pub color_editor_current: Option<[f32; 3]>,
    pub lights: Vec<SceneLight>,
    pub light_editor_visible_fields: Vec<String>,
    pub light_editor_mixed_fields: BTreeMap<String, String>,
    pub shading_brightness_before: f64,
    pub shading_brightness_after: f64,
    pub shader_editor_visible_fields: Vec<String>,
    pub shader_library_dirs: Vec<PathBuf>,
    pub shader_lister_rows: Vec<(String, usize)>,
    pub texture_tiles_u: usize,

    // Win: Listers, Panels, CPlane, Cross Section, Deviation, Gather, Info, Layer Bar, Markup
    pub canvases: Vec<CanvasEntry>,
    pub canvas_lister_rows: Vec<(String, bool, Option<String>)>,
    pub layer_categories: BTreeMap<String, Vec<u32>>,
    pub control_panel_visible: bool,
    pub control_panel_docked: bool,
    pub global_tessellation_on: bool,
    pub global_tessellation_tol: f64,
    pub effective_surface_tol: f64,
    pub cplanes: Vec<ConstructionPlaneAid>,
    pub active_cplane_name: String,
    pub section_slices: Vec<SurfaceSectionSlice>,
    pub promoted_section_curves: Vec<NurbsCurve3D>,
    pub deviation_reports: Vec<(String, DeviationReport)>,
    pub deviation_table_rows: Vec<(String, f64)>,
    pub max_display_threshold_mm: Option<f64>,
    pub deviation_comb_colors: Vec<(&'static str, f64)>,
    pub floating_windows: Vec<FloatingWindowState>,
    pub info_window_fields: BTreeMap<String, String>,
    pub layer_bar_visible: bool,
    pub layer_bar_scroll_arrows: bool,
    pub markups: Vec<String>,
    pub active_markup_idx: usize,
    pub markup_exportable: bool,

    // Win: History, Object Lister, Palette, Reference Manager, SBD, Selection Sets, Shelves, Stages, Variants, Workspace Bar
    pub history_nodes: Vec<(String, Vec<String>)>,
    pub history_suspended: bool,
    pub history_recompute_order: Vec<String>,
    pub history_highlighted_inputs: Vec<String>,
    pub object_lister_rows: Vec<String>,
    pub search_matches: Vec<String>,
    pub search_cycle_idx: usize,
    pub palette_visible: bool,
    pub active_tool_name: Option<String>,
    pub referenced_file: Option<ReferencedFileState>,
    pub sbd_nodes: BTreeMap<String, SbdNode>,
    pub sbd_displayed_links: Vec<(String, String)>,
    pub selection_sets: BTreeMap<String, Vec<String>>,
    pub manual_update_on: bool,
    pub pending_set_selection: Option<String>,
    pub custom_shelves: BTreeMap<String, Vec<ShelfItem>>,
    pub stages: BTreeMap<String, Vec<String>>,
    pub current_stage: String,
    pub variants: BTreeMap<String, StudioVariant>,
    pub hidden_objects: BTreeSet<String>,
    pub workspace_bar_visible: bool,
    pub active_workspace_layout: String,
}

impl std::fmt::Debug for MenuStudio2World {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MenuStudio2World")
            .field("surfaces", &self.surfaces.len())
            .field("curves", &self.curves.len())
            .field("active_environment", &self.active_environment)
            .field("active_workspace_layout", &self.active_workspace_layout)
            .finish()
    }
}

impl Default for MenuStudio2World {
    fn default() -> Self {
        let (owner, files) = new_part_owner();
        let mut environments = BTreeMap::new();
        environments.insert("Default".to_string(), EnvironmentLightRig::default());
        Self {
            owner,
            _files: files,
            studio: StudioShellState::default(),
            surfaces: BTreeMap::new(),
            curves: BTreeMap::new(),
            picked_surfaces: Vec::new(),
            picked_objects: BTreeSet::new(),
            prompt_message: None,
            warning_log: Vec::new(),
            gpu_adapters: vec![GpuAdapterInfo {
                name: "llvmpipe (LLVM)".to_string(),
                driver: "Mesa Lavapipe Vulkan 1.3".to_string(),
                active: true,
            }],
            diagnostics_report: Vec::new(),
            tool_options: BTreeMap::new(),
            tool_defaults: BTreeMap::new(),
            confirmation_dialog: None,
            ao_creases_luminance: 0.0,
            ao_open_luminance: 0.0,
            ao_stale: false,
            camera: default_perspective_camera(),
            camera_fov_before: 45.0,
            camera_focal_length_mm: 35.0,
            camera_horizontal_aov_deg: 54.43,
            diagnostic_light_dir: [0.45, -0.55, 0.70],
            reflection_before: Vec::new(),
            reflection_after: Vec::new(),
            curvature_colors: Vec::new(),
            visual_states: BTreeMap::new(),
            active_surface_diag: BTreeMap::new(),
            environments,
            active_environment: "Default".to_string(),
            hardware_shade_on: false,
            light_source_mode: "All Lights".to_string(),
            using_default_head_light: false,
            hidden_line_on: false,
            hidden_line_occluded_edges_drawn: true,
            vr_headset_connected: false,
            vr_active: false,
            shaders: BTreeMap::new(),
            active_shader: None,
            color_editor_original: None,
            color_editor_current: None,
            lights: Vec::new(),
            light_editor_visible_fields: Vec::new(),
            light_editor_mixed_fields: BTreeMap::new(),
            shading_brightness_before: 0.0,
            shading_brightness_after: 0.0,
            shader_editor_visible_fields: Vec::new(),
            shader_library_dirs: Vec::new(),
            shader_lister_rows: Vec::new(),
            texture_tiles_u: 1,
            canvases: Vec::new(),
            canvas_lister_rows: Vec::new(),
            layer_categories: BTreeMap::new(),
            control_panel_visible: true,
            control_panel_docked: true,
            global_tessellation_on: false,
            global_tessellation_tol: 0.01,
            effective_surface_tol: 0.01,
            cplanes: vec![ConstructionPlaneAid::world("XY")],
            active_cplane_name: "XY".to_string(),
            section_slices: Vec::new(),
            promoted_section_curves: Vec::new(),
            deviation_reports: Vec::new(),
            deviation_table_rows: Vec::new(),
            max_display_threshold_mm: None,
            deviation_comb_colors: Vec::new(),
            floating_windows: Vec::new(),
            info_window_fields: BTreeMap::new(),
            layer_bar_visible: true,
            layer_bar_scroll_arrows: false,
            markups: Vec::new(),
            active_markup_idx: 0,
            markup_exportable: false,
            history_nodes: Vec::new(),
            history_suspended: false,
            history_recompute_order: Vec::new(),
            history_highlighted_inputs: Vec::new(),
            object_lister_rows: Vec::new(),
            search_matches: Vec::new(),
            search_cycle_idx: 0,
            palette_visible: true,
            active_tool_name: None,
            referenced_file: None,
            sbd_nodes: BTreeMap::new(),
            sbd_displayed_links: Vec::new(),
            selection_sets: BTreeMap::new(),
            manual_update_on: false,
            pending_set_selection: None,
            custom_shelves: BTreeMap::new(),
            stages: BTreeMap::new(),
            current_stage: "StageA".to_string(),
            variants: BTreeMap::new(),
            hidden_objects: BTreeSet::new(),
            workspace_bar_visible: true,
            active_workspace_layout: "Default".to_string(),
        }
    }
}

pub(super) fn new_part_owner() -> (MenuStudioOwner, MemoryDocumentFiles) {
    let observations = DesktopObservations::default();
    let files = MemoryDocumentFiles::default();
    let workspace = FileWorkspace::new(observations.clone(), files.clone());
    let mut owner = DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "test".into(),
        MenuStudio2Wake,
        DesktopDispatchOptions::default(),
    );
    owner
        .create_part_document()
        .expect("create active part document");
    (owner, files)
}

pub(super) fn default_perspective_camera() -> NamedViewCamera {
    NamedViewCamera {
        eye: [20.0, -25.0, 15.0],
        target: [0.0, 0.0, 0.0],
        up: [0.0, 0.0, 1.0],
        fov: 45.0_f64.to_radians(),
        projection: ProjectionTypeEnum(86273),
    }
}

pub(super) fn default_bicubic_patch(z_crown: f64) -> NurbsSurfacePatch {
    let mut grid = Vec::with_capacity(4);
    for iu in 0..4 {
        let mut row = Vec::with_capacity(4);
        for iv in 0..4 {
            let x = (iu as f64) * 5.0;
            let y = (iv as f64) * 5.0;
            let z = if (1..=2).contains(&iu) && (1..=2).contains(&iv) {
                z_crown
            } else {
                0.0
            };
            row.push([x, y, z]);
        }
        grid.push(row);
    }
    NurbsSurfacePatch::new(
        3,
        3,
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        grid,
        None,
    )
    .expect("valid bicubic patch")
}

pub(super) fn default_curve(y_offset: f64, z_offset: f64) -> NurbsCurve3D {
    NurbsCurve3D::interpolate_edit_points(
        3,
        &[
            [0.0, y_offset, z_offset],
            [5.0, y_offset + 0.5, z_offset + 0.3],
            [10.0, y_offset + 0.5, z_offset + 0.3],
            [15.0, y_offset, z_offset],
        ],
    )
    .expect("valid cubic NURBS curve")
}

#[given("the MCAD Software is displaying a part in the class-A surfacing workspace")]
fn given_class_a_workspace(world: &mut MenuStudio2World) {
    assert!(
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetWorkspaceEnabled(
                true
            ))
            .expect("enable class-A surfacing workspace")
    );
    let state = world.owner.gui_command_state().expect("gui command state");
    assert!(state.advanced_surfacing.workspace_enabled);
}

#[given("construction history is enabled")]
fn given_construction_history_enabled(world: &mut MenuStudio2World) {
    let doc_id = world
        .owner
        .documents()
        .workspace()
        .active_document()
        .expect("active part document");
    let session = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .expect("active part session");
    let _ = session.snapshot().work_geometry.features().len();
    world.history_suspended = false;
}

#[given("the viewport pointer is idle")]
fn given_viewport_pointer_idle(world: &mut MenuStudio2World) {
    assert_eq!(world.owner.active_surfacing_tool(), None);
}
