// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber BDD bindings for 6 core Class-A Surfacing evaluation & editing features
//! (Extend, Align, Rebuild, Smooth, Diagnostic Shading, Curvature Evaluation — M49 Step 8D;
//! Refs #4253, #4254, #4255, #4261).

mod harness;
mod steps_align;
mod steps_curvature;
mod steps_diagnostic;
mod steps_extend;
mod steps_rebuild;
mod steps_smooth;

use crate::files::MemoryDocumentFiles;
use cucumber::{World as _, WriterExt as _, given, writer, writer::Stats as _};
use harness::{EvalOwner, new_part_owner, open_disposable_fixture, resolve_feature_path};
use oblikovati_gui::GuiAdvancedSurfacingAction;
use oblikovati_head::HeadWork;
use oblikovati_model::feature::non_parametric_base::BrepBodyModel;
use oblikovati_model::surfacing::align_rebuild::{
    SurfaceEdgeContinuityReport, SurfaceRebuildResult,
};
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_model::surfacing::tool_contract::ContinuityOrder;
use oblikovati_model::surfacing::trim_extend::{CurveOnSurface2D, ExtendMode};
use oblikovati_viewport::ViewportDiagnosticShader;

#[derive(cucumber::World)]
struct SurfacingEvalWorld {
    owner: EvalOwner,
    files: MemoryDocumentFiles,
    patches: Vec<NurbsSurfacePatch>,
    curves: Vec<NurbsCurve3D>,
    bodies: Vec<BrepBodyModel>,

    // Extend state
    extend_mode: ExtendMode,
    extend_merge: bool,
    extend_by_distance: bool,
    extend_percentage_enabled: bool,
    extended_patch: Option<NurbsSurfacePatch>,
    extension_separate_patch: Option<NurbsSurfacePatch>,

    // Align state
    align_continuity: ContinuityOrder,
    align_lock_position_row: bool,
    align_project_view_vec: Option<[f64; 3]>,
    p1_before_align: Option<NurbsSurfacePatch>,
    p2_locked_edge_row: Option<Vec<[f64; 3]>>,
    aligned_p2: Option<NurbsSurfacePatch>,
    aligned_report: Option<SurfaceEdgeContinuityReport>,
    projected_cos: Option<CurveOnSurface2D>,
    projected_curve_aligned: Option<NurbsCurve3D>,
    trimmed_body: Option<BrepBodyModel>,
    align_refusal_prompt: Option<String>,
    halfway_pair_before: Option<(NurbsSurfacePatch, NurbsSurfacePatch)>,
    halfway_pair_after: Option<(NurbsSurfacePatch, NurbsSurfacePatch)>,

    // Rebuild state
    rebuild_non_rational: bool,
    rebuild_reduce_tolerance_mm: Option<f64>,
    rebuild_result: Option<SurfaceRebuildResult>,

    // Smooth state
    smooth_fixed_edges: bool,
    smooth_check_deviation: bool,
    smooth_original: Option<NurbsSurfacePatch>,
    smooth_current: Option<NurbsSurfacePatch>,
    smooth_step_deviations_mm: Vec<f64>,
    smooth_blended: Option<NurbsSurfacePatch>,

    // Diagnostic shading state
    active_shader: Option<ViewportDiagnosticShader>,
    zebra_edge_jump_before: f64,
    curvature_map_range: Option<(f64, f64)>,
    curvature_map_colors: Vec<[f32; 4]>,
    flipped_patch: Option<NurbsSurfacePatch>,
    orientation_sample_rgba: Option<[f32; 4]>,

    // Curvature evaluation state
    iso_target_gaussian: Option<f64>,
    iso_cos_curves: Vec<CurveOnSurface2D>,
    sphere_patch: Option<NurbsSurfacePatch>,
    sphere_gaussian_mm2: Vec<f64>,
}

impl std::fmt::Debug for SurfacingEvalWorld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SurfacingEvalWorld")
            .field("patches", &self.patches.len())
            .field("curves", &self.curves.len())
            .field("active_shader", &self.active_shader.map(|s| s.mode))
            .finish()
    }
}

impl Default for SurfacingEvalWorld {
    fn default() -> Self {
        let (owner, files) = new_part_owner();
        Self {
            owner,
            files,
            patches: Vec::new(),
            curves: Vec::new(),
            bodies: Vec::new(),
            extend_mode: ExtendMode::Extrapolate,
            extend_merge: false,
            extend_by_distance: true,
            extend_percentage_enabled: false,
            extended_patch: None,
            extension_separate_patch: None,
            align_continuity: ContinuityOrder::G2Curvature,
            align_lock_position_row: false,
            align_project_view_vec: None,
            p1_before_align: None,
            p2_locked_edge_row: None,
            aligned_p2: None,
            aligned_report: None,
            projected_cos: None,
            projected_curve_aligned: None,
            trimmed_body: None,
            align_refusal_prompt: None,
            halfway_pair_before: None,
            halfway_pair_after: None,
            rebuild_non_rational: false,
            rebuild_reduce_tolerance_mm: None,
            rebuild_result: None,
            smooth_fixed_edges: true,
            smooth_check_deviation: true,
            smooth_original: None,
            smooth_current: None,
            smooth_step_deviations_mm: Vec::new(),
            smooth_blended: None,
            active_shader: None,
            zebra_edge_jump_before: 0.0,
            curvature_map_range: None,
            curvature_map_colors: Vec::new(),
            flipped_patch: None,
            orientation_sample_rgba: None,
            iso_target_gaussian: None,
            iso_cos_curves: Vec::new(),
            sphere_patch: None,
            sphere_gaussian_mm2: Vec::new(),
        }
    }
}

impl SurfacingEvalWorld {
    pub(super) fn load_fixture(&mut self, rel_fixture_path: &str) {
        let loaded = open_disposable_fixture(&mut self.owner, &self.files, rel_fixture_path);
        self.patches = loaded.patches;
        self.curves = loaded.curves;
        self.bodies = loaded.bodies;
    }

    pub(super) fn ensure_fixture(&mut self, rel_fixture_path: &str) {
        if self.patches.is_empty() {
            self.load_fixture(rel_fixture_path);
        }
    }
}

#[given("the MCAD Software is displaying a part in the class-A surfacing workspace")]
fn given_class_a_workspace(world: &mut SurfacingEvalWorld) {
    assert!(
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetWorkspaceEnabled(
                true
            ))
            .expect("enable class-A surfacing workspace")
    );
    let state = world.owner.gui_command_state().expect("gui command state");
    assert!(
        state.advanced_surfacing.workspace_enabled,
        "class-A surfacing workspace must be active"
    );
}

#[given("construction history is enabled")]
fn given_construction_history_enabled(world: &mut SurfacingEvalWorld) {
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
    let _history_len = session.snapshot().work_geometry.features().len();
}

#[given("the viewport pointer is idle")]
fn given_viewport_pointer_idle(world: &mut SurfacingEvalWorld) {
    assert_eq!(
        world.owner.active_surfacing_tool(),
        None,
        "viewport pointer should start idle with no active tool"
    );
}

#[given(regex = r#"^a disposable copy of the native fixture "([^"]+)" is open$"#)]
fn given_disposable_fixture_open(world: &mut SurfacingEvalWorld, fixture_rel: String) {
    world.load_fixture(&fixture_rel);
}

fn run_feature_suite(rel_feature: &str, expected_min_steps: usize) {
    let Some(feature_path) = resolve_feature_path(rel_feature) else {
        eprintln!("skipping {rel_feature}: set OBK_BDD_ROOT to MCAD-Scenarios checkout");
        return;
    };
    let name = rel_feature.to_string();
    std::thread::Builder::new()
        .name(format!("bdd-{name}"))
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            let result = futures::executor::block_on(
                SurfacingEvalWorld::cucumber()
                    .max_concurrent_scenarios(1)
                    .with_writer(writer::Basic::stdout().summarized().normalized())
                    .with_default_cli()
                    .fail_on_skipped_with(|_, _, _| true)
                    .run(feature_path),
            );
            assert_eq!(
                result.failed_steps(),
                0,
                "expected 0 failed steps in {name}"
            );
            assert_eq!(
                result.skipped_steps(),
                0,
                "expected 0 skipped steps in {name}"
            );
            assert!(
                result.passed_steps() >= expected_min_steps,
                "expected >= {expected_min_steps} passed steps in {name}, got {}",
                result.passed_steps()
            );
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn extend_surface_class_a_bdd_scenarios() {
    run_feature_suite(
        "features/advanced-surfacing/extend-surface-class-a/extend-surface-class-a.feature",
        18,
    );
}

#[test]
fn align_continuity_bdd_scenarios() {
    run_feature_suite(
        "features/advanced-surfacing/align-continuity/align-continuity.feature",
        36,
    );
}

#[test]
fn rebuild_surface_bdd_scenarios() {
    run_feature_suite(
        "features/advanced-surfacing/rebuild-surface/rebuild-surface.feature",
        19,
    );
}

#[test]
fn smooth_surface_bdd_scenarios() {
    run_feature_suite(
        "features/advanced-surfacing/smooth-surface/smooth-surface.feature",
        19,
    );
}

#[test]
fn diagnostic_shading_bdd_scenarios() {
    run_feature_suite(
        "features/advanced-surfacing/diagnostic-shading/diagnostic-shading.feature",
        19,
    );
}

#[test]
fn curvature_evaluation_bdd_scenarios() {
    run_feature_suite(
        "features/advanced-surfacing/curvature-evaluation/curvature-evaluation.feature",
        13,
    );
}
