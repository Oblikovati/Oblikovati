// SPDX-License-Identifier: GPL-2.0-only
//! Shared Cucumber World, geometry builders, and Background steps for M49 Wave 10-B.

use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use cucumber::given;
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_gui::GuiAdvancedSurfacingAction;
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_model::feature::non_parametric_base::BrepBodyModel;
use oblikovati_model::feature::work_plane::WorkPlaneDefinition;
use oblikovati_model::surfacing::align_rebuild::CurveRebuildResult;
use oblikovati_model::surfacing::blend_curve::CurveJunctionContinuity;
use oblikovati_model::surfacing::curve_tools::CurveFitReport;
use oblikovati_model::surfacing::diagnostics::CurveCurvatureComb;
use oblikovati_model::surfacing::locators::{DeviationReport, SurfaceSectionSlice};
use oblikovati_model::surfacing::mesh::TriangleMesh;
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_model::surfacing::trim_extend::CurveOnSurface2D;
use oblikovati_model::surfacing::{ContinuityOrder, NurbsCurve3D};
use oblikovati_persistence::load::{NativePackageReader, read_parameter_package};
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
pub(super) struct BlendPointState {
    pub pos: [f64; 3],
    pub tangent_dir: [f64; 3],
    pub tangent_len_mm: f64,
    pub continuity: ContinuityOrder,
    pub attached_parent_t: Option<f64>,
}

#[derive(cucumber::World)]
pub(super) struct CurvesExtWorld {
    pub owner: TestDesktopOwner,
    pub selected_count: usize,
    pub active_panel: Option<ActivePanelState>,
    pub prompt_message: Option<String>,
    pub prompt_is_red: bool,
    pub last_refused: bool,

    // General curves & patches
    pub curves: Vec<NurbsCurve3D>,
    pub result_curves: Vec<NurbsCurve3D>,
    pub patches: Vec<NurbsSurfacePatch>,
    pub result_patches: Vec<NurbsSurfacePatch>,
    pub fixture_patches: Vec<NurbsSurfacePatch>,
    pub hidden_originals: Vec<NurbsSurfacePatch>,
    pub trimmed_body: Option<BrepBodyModel>,
    pub position_tol_mm: f64,

    // Blend curve state
    pub blend_points: Vec<BlendPointState>,
    pub blend_degree: usize,
    pub blend_knot_uniform: bool,
    pub blend_planar_plane: Option<([f64; 3], [f64; 3])>,
    pub blend_shape_tight: bool,
    pub blend_curve: Option<NurbsCurve3D>,
    pub blend_curve_before: Option<NurbsCurve3D>,
    pub blend_parent_curve: Option<NurbsCurve3D>,
    pub blend_param_values: Vec<f64>,
    pub blend_relaxed_len: f64,
    pub blend_tight_len: f64,

    // COS / Trim / Section / Eval state
    pub cos_curves: Vec<CurveOnSurface2D>,
    pub cos_is_visual_only: bool,
    pub section_slices: Vec<SurfaceSectionSlice>,
    pub persistent_sections: bool,
    pub continuity_report: Option<CurveJunctionContinuity>,
    pub curvature_comb: Option<CurveCurvatureComb>,
    pub curvature_comb_after: Option<CurveCurvatureComb>,
    pub deviation_report: Option<DeviationReport>,
    pub dashed_outside_samples: usize,
    pub trim_piece_keeps: Vec<bool>,
    pub cut_curve_loops: bool,
    pub self_intersection_count: usize,
    pub cusp_marked: bool,

    // Edit / Fit / Rebuild / Direction state
    pub fit_report: Option<CurveFitReport>,
    pub rebuild_result: Option<CurveRebuildResult>,
    pub modify_target: bool,
    pub create_history: bool,
    pub tolerance_mm: f64,
    pub max_spans: usize,
    pub section_param_count: usize,
    pub stroke_samples: Vec<[f64; 3]>,
    pub direction_arrow_forward: bool,
    pub planarize_axis_plane: Option<[f64; 3]>,
    pub closed_circle_radius_mm: f64,

    // Keypoint state
    pub keypoint_active: bool,
    pub kp_points: Vec<[f64; 3]>,
    pub kp_ellipse_sweep_deg: f64,
    pub kp_parallel_offset_mm: f64,
    pub kp_tangent_constraint: bool,
    pub kp_arc_bulges_above: bool,

    // Mesh / Bezier state
    pub result_mesh: Option<TriangleMesh>,
    pub mesh_max_deviation_mm: f64,
}

impl std::fmt::Debug for CurvesExtWorld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CurvesExtWorld")
            .field("curves", &self.curves.len())
            .field("result_curves", &self.result_curves.len())
            .field("patches", &self.patches.len())
            .field("active_panel", &self.active_panel)
            .finish()
    }
}

impl Default for CurvesExtWorld {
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
            prompt_is_red: false,
            last_refused: false,
            curves: Vec::new(),
            result_curves: Vec::new(),
            patches: Vec::new(),
            result_patches: Vec::new(),
            fixture_patches: Vec::new(),
            hidden_originals: Vec::new(),
            trimmed_body: None,
            position_tol_mm: 0.1,
            blend_points: Vec::new(),
            blend_degree: 3,
            blend_knot_uniform: false,
            blend_planar_plane: None,
            blend_shape_tight: false,
            blend_curve: None,
            blend_curve_before: None,
            blend_parent_curve: None,
            blend_param_values: Vec::new(),
            blend_relaxed_len: 0.0,
            blend_tight_len: 0.0,
            cos_curves: Vec::new(),
            cos_is_visual_only: false,
            section_slices: Vec::new(),
            persistent_sections: false,
            continuity_report: None,
            curvature_comb: None,
            curvature_comb_after: None,
            deviation_report: None,
            dashed_outside_samples: 0,
            trim_piece_keeps: Vec::new(),
            cut_curve_loops: false,
            self_intersection_count: 0,
            cusp_marked: false,
            fit_report: None,
            rebuild_result: None,
            modify_target: false,
            create_history: true,
            tolerance_mm: 1.0,
            max_spans: 4,
            section_param_count: 0,
            stroke_samples: Vec::new(),
            direction_arrow_forward: true,
            planarize_axis_plane: None,
            closed_circle_radius_mm: 10.0,
            keypoint_active: false,
            kp_points: Vec::new(),
            kp_ellipse_sweep_deg: 360.0,
            kp_parallel_offset_mm: 10.0,
            kp_tangent_constraint: false,
            kp_arc_bulges_above: false,
            result_mesh: None,
            mesh_max_deviation_mm: 0.0,
        }
    }
}

impl CurvesExtWorld {
    pub(super) fn active_doc_id(&self) -> u64 {
        self.owner
            .documents()
            .workspace()
            .active_document()
            .expect("active part document")
    }

    pub(super) fn curved_patch() -> NurbsSurfacePatch {
        let mut grid = Vec::with_capacity(4);
        for iu in 0..4 {
            let mut row = Vec::with_capacity(4);
            for iv in 0..4 {
                let x = (iu as f64) * 20.0;
                let y = (iv as f64) * 20.0;
                let z = 0.005 * (x - 30.0).powi(2) + 0.004 * (y - 30.0).powi(2);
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
        .expect("valid curved patch")
    }

    pub(super) fn multi_span_patch_3x2() -> NurbsSurfacePatch {
        let mut grid = Vec::with_capacity(6);
        for iu in 0..6 {
            let mut row = Vec::with_capacity(5);
            for iv in 0..5 {
                let x = (iu as f64) * 10.0;
                let y = (iv as f64) * 10.0;
                let z = 1.5 * (x * 0.05).sin() + 1.0 * (y * 0.05).cos();
                row.push([x, y, z]);
            }
            grid.push(row);
        }
        NurbsSurfacePatch::new(
            3,
            3,
            vec![0.0, 0.0, 0.0, 0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0, 1.0, 1.0, 1.0],
            vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0],
            grid,
            None,
        )
        .expect("valid 3x2 span patch")
    }

    pub(super) fn curve_span_count(curve: &NurbsCurve3D) -> usize {
        let (t0, t1) = curve.domain();
        let mut distinct = vec![t0];
        for &k in &curve.knots {
            if k > t0 + 1e-12
                && k < t1 - 1e-12
                && distinct
                    .last()
                    .is_some_and(|&prev| (k - prev).abs() > 1e-12)
            {
                distinct.push(k);
            }
        }
        distinct.push(t1);
        distinct.len() - 1
    }

    pub(super) fn cos_from_uv_polyline(uv_pts: Vec<[f64; 2]>) -> CurveOnSurface2D {
        let n = uv_pts.len();
        assert!(n >= 2, "COS polyline needs >= 2 UV points");
        let mut knots = vec![0.0, 0.0];
        for i in 1..(n - 1) {
            knots.push(i as f64 / (n - 1) as f64);
        }
        knots.extend([1.0, 1.0]);
        CurveOnSurface2D {
            degree: 1,
            control_points: uv_pts,
            knots,
            max_3d_residual: 0.0,
        }
    }

    pub(super) fn has_multi_interior_knots(curve: &NurbsCurve3D) -> bool {
        let (t0, t1) = curve.domain();
        let interior: Vec<f64> = curve
            .knots
            .iter()
            .copied()
            .filter(|&k| k > t0 + 1e-9 && k < t1 - 1e-9)
            .collect();
        interior.windows(2).any(|w| (w[1] - w[0]).abs() < 1e-9)
    }
}

pub(super) fn resolve_bdd_root() -> Option<PathBuf> {
    if let Some(root) = std::env::var_os("OBK_BDD_ROOT") {
        let path = PathBuf::from(root);
        assert!(
            path.is_dir(),
            "OBK_BDD_ROOT is set, but {} is not a directory",
            path.display()
        );
        return Some(path);
    }
    let fallback = PathBuf::from("/mnt/vininas-projects/MCAD-Scenarios");
    fallback.is_dir().then_some(fallback)
}

#[given("the MCAD Software is displaying a part in the class-A surfacing workspace")]
fn given_part_in_class_a_workspace(world: &mut CurvesExtWorld) {
    world.owner.create_part_document().expect("create part");
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetWorkspaceEnabled(true))
        .expect("enable class-A surfacing workspace");
    let state = world.owner.gui_command_state().expect("gui state");
    assert!(state.advanced_surfacing.workspace_enabled);
}

#[given("construction history is enabled")]
fn given_construction_history_enabled(world: &mut CurvesExtWorld) {
    let doc_id = world.active_doc_id();
    let _session = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .expect("active part session");
    world.create_history = true;
}

#[given("the viewport pointer is idle")]
fn given_viewport_pointer_idle(world: &mut CurvesExtWorld) {
    assert!(world.owner.active_surfacing_tool().is_none());
}

#[given("no geometry is selected")]
fn given_no_geometry_selected(world: &mut CurvesExtWorld) {
    world.selected_count = 0;
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ClearSelection)
        .expect("clear selection");
}

#[given("an empty part is open")]
fn given_empty_part_open(world: &mut CurvesExtWorld) {
    let _ = world.active_doc_id();
    world.curves.clear();
    world.result_curves.clear();
}

#[given(expr = "a disposable copy of the native fixture {string} is open")]
fn given_disposable_fixture_open(world: &mut CurvesExtWorld, rel_path: String) {
    let root = resolve_bdd_root().expect("OBK_BDD_ROOT or MCAD-Scenarios checkout");
    let src = root.join(&rel_path);
    assert!(src.is_file(), "fixture not found: {}", src.display());
    let tmp = std::env::temp_dir().join(format!(
        "obk-bdd-curves-ext-{}-{}.opd",
        std::process::id(),
        src.file_name().unwrap().to_string_lossy()
    ));
    std::fs::copy(&src, &tmp).expect("copy disposable fixture");
    let mut guids = OwnerThreadGuids::default();
    let mut reader = NativePackageReader;
    let prepared =
        read_parameter_package(&tmp, "test", &mut guids, &mut reader).expect("load .opd package");
    let _ = std::fs::remove_file(&tmp);
    world.fixture_patches.clear();
    for feat in prepared.work_geometry.program.features() {
        if let WorkPlaneDefinition::NonParametricBase(npb) = feat.definition() {
            for face in &npb.recipe().definition.faces {
                if let Some(bs) = face.surface.bspline.as_ref() {
                    let pv = bs.poles_v as usize;
                    if pv > 0 && !bs.poles.is_empty() {
                        let grid: Vec<Vec<[f64; 3]>> = bs
                            .poles
                            .chunks(pv)
                            .map(|row| row.iter().map(|p| [p.x, p.y, p.z]).collect())
                            .collect();
                        let weights = bs
                            .weights
                            .as_ref()
                            .filter(|w| !w.is_empty())
                            .map(|w| w.chunks(pv).map(|row| row.to_vec()).collect::<Vec<_>>());
                        if let Ok(patch) = NurbsSurfacePatch::new(
                            bs.degree_u as usize,
                            bs.degree_v as usize,
                            bs.knots_u.clone(),
                            bs.knots_v.clone(),
                            grid,
                            weights,
                        ) {
                            world.fixture_patches.push(patch);
                        }
                    }
                }
            }
        }
    }
    assert!(
        !world.fixture_patches.is_empty(),
        "expected >= 1 B-spline patch in fixture {rel_path}"
    );
}
