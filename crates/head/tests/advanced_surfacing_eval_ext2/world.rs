// SPDX-License-Identifier: GPL-2.0-only
//! Shared Cucumber World, canvas/markup/clip/history state, and Background steps
//! for M49 Wave 11-B (Evaluation, Locators, Paint & Misc Part 2).

use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use cucumber::given;
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_gui::GuiAdvancedSurfacingAction;
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::deform::MarkupLayer;
use oblikovati_model::surfacing::locators::LocatorRegistry;
use oblikovati_model::surfacing::mesh::TriangleMesh;
use oblikovati_model::surfacing::primary_surfaces::{NurbsSurfacePatch, SkinOptions};
use oblikovati_model::surfacing::studio::{BookmarkManager, DisplayLayerManager};
use oblikovati_model::surfacing::trim_extend::CurveOnSurface2D;
use oblikovati_session::files::FileWorkspace;
use std::path::PathBuf;

#[derive(Clone)]
pub(super) struct TestWake;

impl DispatchWakeup for TestWake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

pub(super) type TestDesktopOwner = DesktopOwner<
    DesktopObservations,
    DesktopObservations,
    MemoryDocumentFiles,
    OwnerThreadGuids,
    DesktopObservations,
    TestWake,
>;

#[derive(Clone, Debug)]
pub(super) struct ActivePanelState {
    pub tool_name: String,
    pub modal_title: Option<String>,
    pub direct_start: bool,
}

#[derive(Clone, Debug)]
pub(super) struct MassPropertiesReport {
    pub surface_area_mm2: f64,
    pub volume_mm3: Option<f64>,
    pub volume_label: String,
    pub centroid: [f64; 3],
}

#[derive(Clone, Debug)]
pub(super) struct CurvatureExtremumMarker {
    pub label: String,
    pub position: [f64; 3],
    pub kappa: f64,
}

#[derive(Clone, Debug)]
pub(super) struct PlaneDeviationResult {
    pub min_signed: f64,
    pub max_signed: f64,
    pub mean_signed: f64,
    pub max_abs: f64,
}

#[derive(Clone, Debug)]
pub(super) struct CanvasTextItem {
    pub text: String,
    pub position: [f64; 2],
    pub font: String,
    pub color_rgba: [f32; 4],
    pub style: String,
    pub editable: bool,
}

#[derive(Clone, Debug)]
pub(super) struct LayerTransform2D {
    pub translate_x: f64,
    pub translate_y: f64,
    pub rotate_deg: f64,
    pub scale_x: f64,
    pub scale_y: f64,
}

impl Default for LayerTransform2D {
    fn default() -> Self {
        Self {
            translate_x: 0.0,
            translate_y: 0.0,
            rotate_deg: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
        }
    }
}

/// 64x64 RGBA pixel buffer representing an active sketch canvas layer.
#[derive(Clone, Debug)]
pub(super) struct SketchCanvasLayer {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<[f32; 4]>,
    pub has_image: bool,
    pub transform: LayerTransform2D,
    pub text_items: Vec<CanvasTextItem>,
    pub strokes: Vec<Vec<[f64; 2]>>,
}

impl SketchCanvasLayer {
    pub(super) fn new_transparent(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![[0.0, 0.0, 0.0, 0.0]; width * height],
            has_image: false,
            transform: LayerTransform2D::default(),
            text_items: Vec::new(),
            strokes: Vec::new(),
        }
    }

    pub(super) fn pixel(&self, x: usize, y: usize) -> [f32; 4] {
        self.pixels[y * self.width + x]
    }

    pub(super) fn blend_over(&mut self, x: usize, y: usize, color: [f32; 4]) {
        if x >= self.width || y >= self.height {
            return;
        }
        let dst = self.pixels[y * self.width + x];
        let sa = color[3].clamp(0.0, 1.0);
        let da = dst[3].clamp(0.0, 1.0);
        let out_a = sa + da * (1.0 - sa);
        if out_a <= 1e-6 {
            self.pixels[y * self.width + x] = [0.0; 4];
            return;
        }
        let mut out = [0.0; 4];
        for c in 0..3 {
            out[c] = (color[c] * sa + dst[c] * da * (1.0 - sa)) / out_a;
        }
        out[3] = out_a;
        self.pixels[y * self.width + x] = out;
    }

    pub(super) fn erase_pixel(&mut self, x: usize, y: usize, strength: f32) {
        if x >= self.width || y >= self.height {
            return;
        }
        let dst = &mut self.pixels[y * self.width + x];
        let remain = (1.0 - strength.clamp(0.0, 1.0)).clamp(0.0, 1.0);
        dst[3] *= remain;
        if dst[3] <= 1e-6 {
            *dst = [0.0, 0.0, 0.0, 0.0];
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct SkinHistoryRecord {
    pub options: SkinOptions,
    pub input_curves: Vec<NurbsCurve3D>,
    pub input_curves_highlighted: bool,
    pub options_open: bool,
}

#[derive(Clone, Debug)]
pub(super) struct SurfaceGeoReport {
    pub u_degree: usize,
    pub v_degree: usize,
    pub u_spans: usize,
    pub v_spans: usize,
    pub poles_u: usize,
    pub poles_v: usize,
}

#[derive(cucumber::World)]
pub(super) struct EvalExt2World {
    pub owner: TestDesktopOwner,
    pub selected_count: usize,
    pub active_panel: Option<ActivePanelState>,
    pub prompt_message: Option<String>,

    // Geometry & evaluation state
    pub patches: Vec<NurbsSurfacePatch>,
    pub curves: Vec<NurbsCurve3D>,
    pub cos_curves: Vec<CurveOnSurface2D>,
    pub mesh: Option<TriangleMesh>,
    pub mesh_shell_tri_ranges: Vec<std::ops::Range<usize>>,
    pub mass_report: Option<MassPropertiesReport>,
    pub curvature_markers: Vec<CurvatureExtremumMarker>,
    pub wad_impact_curves: Vec<Vec<[f64; 3]>>,
    pub ground_z: f64,

    // Locator & measurement state
    pub locator_registry: LocatorRegistry,
    pub angle_points: Vec<[f64; 3]>,
    pub measured_angle_deg: Option<f64>,
    pub measured_arc_length: Option<f64>,
    pub measured_diameter: Option<f64>,
    pub measured_radius: Option<f64>,
    pub radius_label: Option<String>,
    pub is_true_circle: bool,
    pub plane_origin: [f64; 3],
    pub plane_normal: [f64; 3],
    pub plane_deviation: Option<PlaneDeviationResult>,

    // Markup & Paint canvas state
    pub bookmarks: BookmarkManager,
    pub markup_layers: Vec<MarkupLayer>,
    pub active_markup_idx: Option<usize>,
    pub markup_view_active: bool,
    pub canvas: Option<SketchCanvasLayer>,
    pub active_brush_color: [f32; 4],
    pub airbrush_pass_alphas: Vec<f32>,
    pub brush_stroke_width_px: usize,
    pub brush_antialiased_edge_px: usize,
    pub pending_text_pos: Option<[f64; 2]>,

    // Object edit, precision, query-edit, orientation, layers, clip
    pub boundary_constraint_tangent: bool,
    pub curve_before_edit: Option<NurbsCurve3D>,
    pub patch_before_edit: Option<NurbsSurfacePatch>,
    pub isoparms_per_span: usize,
    pub skin_history: Option<SkinHistoryRecord>,
    pub geo_report: Option<SurfaceGeoReport>,
    pub visual_orientation_flipped: bool,
    pub layer_manager: DisplayLayerManager,
    pub section_curve_ids: Vec<(String, NurbsCurve3D)>,
    pub clip_enabled: bool,
    pub clip_plane_origin: [f64; 3],
    pub clip_plane_normal: [f64; 3],
    pub clip_visible_tris: usize,
    pub clip_section_polylines: Vec<Vec<[f64; 3]>>,
}

impl std::fmt::Debug for EvalExt2World {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EvalExt2World")
            .field("patches", &self.patches.len())
            .field("curves", &self.curves.len())
            .field("active_panel", &self.active_panel)
            .finish()
    }
}

impl Default for EvalExt2World {
    fn default() -> Self {
        let observations = DesktopObservations::default();
        let workspace = FileWorkspace::new(observations.clone(), MemoryDocumentFiles::default());
        let owner = DesktopOwner::new(
            workspace,
            OwnerThreadGuids::default(),
            observations,
            "test".into(),
            TestWake,
            DesktopDispatchOptions::default(),
        );
        Self {
            owner,
            selected_count: 0,
            active_panel: None,
            prompt_message: None,
            patches: Vec::new(),
            curves: Vec::new(),
            cos_curves: Vec::new(),
            mesh: None,
            mesh_shell_tri_ranges: Vec::new(),
            mass_report: None,
            curvature_markers: Vec::new(),
            wad_impact_curves: Vec::new(),
            ground_z: 0.0,
            locator_registry: LocatorRegistry::new(),
            angle_points: Vec::new(),
            measured_angle_deg: None,
            measured_arc_length: None,
            measured_diameter: None,
            measured_radius: None,
            radius_label: None,
            is_true_circle: false,
            plane_origin: [0.0, 0.0, 0.0],
            plane_normal: [0.0, 0.0, 1.0],
            plane_deviation: None,
            bookmarks: BookmarkManager::new(),
            markup_layers: Vec::new(),
            active_markup_idx: None,
            markup_view_active: true,
            canvas: None,
            active_brush_color: [0.2, 0.2, 0.2, 1.0],
            airbrush_pass_alphas: Vec::new(),
            brush_stroke_width_px: 0,
            brush_antialiased_edge_px: 0,
            pending_text_pos: None,
            boundary_constraint_tangent: false,
            curve_before_edit: None,
            patch_before_edit: None,
            isoparms_per_span: 1,
            skin_history: None,
            geo_report: None,
            visual_orientation_flipped: false,
            layer_manager: DisplayLayerManager::new(),
            section_curve_ids: Vec::new(),
            clip_enabled: false,
            clip_plane_origin: [0.0, 0.0, 0.0],
            clip_plane_normal: [1.0, 0.0, 0.0],
            clip_visible_tris: 0,
            clip_section_polylines: Vec::new(),
        }
    }
}

pub(super) fn resolve_bdd_root() -> Option<PathBuf> {
    if let Some(root) = std::env::var_os("OBK_BDD_ROOT") {
        let path = PathBuf::from(root);
        assert!(
            path.is_dir(),
            "OBK_BDD_ROOT does not exist: {}",
            path.display()
        );
        return Some(path);
    }
    let fallback = PathBuf::from("/mnt/vininas-projects/MCAD-Scenarios");
    fallback.is_dir().then_some(fallback)
}

#[given("the MCAD Software is displaying a part in the class-A surfacing workspace")]
fn given_class_a_workspace(world: &mut EvalExt2World) {
    world
        .owner
        .create_part_document()
        .expect("create active part document");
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
fn given_construction_history_enabled(world: &mut EvalExt2World) {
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
}

#[given("the viewport pointer is idle")]
fn given_viewport_pointer_idle(world: &mut EvalExt2World) {
    assert_eq!(world.owner.active_surfacing_tool(), None);
}

#[given("no geometry is selected")]
fn given_no_geometry_selected(world: &mut EvalExt2World) {
    world.selected_count = 0;
}
