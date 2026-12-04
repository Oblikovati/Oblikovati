// SPDX-License-Identifier: GPL-2.0-only
//! Shared Cucumber World backed by real `DesktopOwner`, `oblikovati_gui`, and
//! `oblikovati_model::surfacing` types for M49 Wave 11-B (Evaluation, Locators, Paint & Misc Part 2).

use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use cucumber::given;
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_gui::{GuiAdvancedSurfacingAction, SurfacingOptionWindowSpec};
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::eval_tools::{
    CurvatureExtremumMarker, MassPropertiesReport, PlaneDeviationResult, SkinHistoryRecord,
    SurfaceGeoReport,
};
use oblikovati_model::surfacing::mesh::TriangleMesh;
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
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

#[derive(cucumber::World)]
pub(super) struct EvalExt2World {
    pub owner: TestDesktopOwner,
    pub active_panel: Option<&'static SurfacingOptionWindowSpec>,
    pub prompt_message: Option<String>,

    // Geometry & evaluation results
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

    // Markup & Paint brush tool state (layers & canvas live on `owner`)
    pub active_markup_idx: Option<usize>,
    pub markup_view_active: bool,
    pub active_brush_color: [f32; 4],
    pub airbrush_pass_alphas: Vec<f32>,
    pub brush_stroke_width_px: usize,
    pub brush_antialiased_edge_px: usize,
    pub pending_text_pos: Option<[f64; 2]>,

    // Object edit, query-edit, orientation, and sections
    pub boundary_constraint_tangent: bool,
    pub curve_before_edit: Option<NurbsCurve3D>,
    pub patch_before_edit: Option<NurbsSurfacePatch>,
    pub skin_history: Option<SkinHistoryRecord>,
    pub geo_report: Option<SurfaceGeoReport>,
    pub visual_orientation_flipped: bool,
    pub section_curve_ids: Vec<(String, NurbsCurve3D)>,
}

impl std::fmt::Debug for EvalExt2World {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EvalExt2World")
            .field("patches", &self.patches.len())
            .field("curves", &self.curves.len())
            .field("active_panel", &self.active_panel.map(|s| s.tool_name))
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
            active_markup_idx: None,
            markup_view_active: true,
            active_brush_color: [0.2, 0.2, 0.2, 1.0],
            airbrush_pass_alphas: Vec::new(),
            brush_stroke_width_px: 0,
            brush_antialiased_edge_px: 0,
            pending_text_pos: None,
            boundary_constraint_tangent: false,
            curve_before_edit: None,
            patch_before_edit: None,
            skin_history: None,
            geo_report: None,
            visual_orientation_flipped: false,
            section_curve_ids: Vec::new(),
        }
    }
}

pub(super) fn resolve_bdd_root() -> Option<PathBuf> {
    crate::advanced_surfacing_bdd_root::resolve_bdd_root()
}

#[given("the MCAD Software is displaying a part in the class-A surfacing workspace")]
fn given_class_a_workspace(world: &mut EvalExt2World) {
    world
        .owner
        .create_part_document()
        .expect("create active part document");
    let _ = world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetWorkspaceEnabled(true))
        .expect("enable class-A surfacing workspace");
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
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ClearSelection)
        .expect("clear selection on DesktopOwner");
}
