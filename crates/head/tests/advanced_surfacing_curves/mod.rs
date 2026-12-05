// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber BDD bindings for 7 Curves, Blend Curves, CV Edit, and Symmetry
//! Class-A surfacing features (M49 Step 9A; #4249, #4250, #4261).

mod steps_curves;
mod steps_cv_edit;
mod steps_cv_sculpt;
mod steps_fillet_blend;
mod steps_modals;
mod steps_symmetry;

use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use cucumber::{World as _, WriterExt as _, given, writer, writer::Stats as _};
use oblikovati_api::client::Client;
use oblikovati_automation::dispatch::{DispatchWakeup, QueuedCaller};
use oblikovati_gui::{
    CurveFilletOptionsWindow, GuiAdvancedSurfacingAction, GuiAdvancedSurfacingState,
    GuiSurfacingToolKind, MoveCvNormalOptionsWindow, NewCvCurveOptionsWindow,
    NewEditPointCurveOptionsWindow, SymmetricModelingOptionsWindow, TransformCvOptionsWindow,
    advanced_surfacing_ribbon_panels,
};
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_model::feature::non_parametric_base::BrepBodyModel;
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_model::feature::surfacing_feature::SurfacingOperation;
use oblikovati_model::feature::work_plane::WorkPlaneDefinition;
use oblikovati_model::surfacing::blend_curve::{BlendCurveSpec, CurveEnd};
use oblikovati_model::surfacing::curve_tools::CurveFilletResult;
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_model::surfacing::{ContinuityOrder, NurbsCurve3D, SymmetryPlane};
use oblikovati_persistence::load::{NativePackageReader, read_parameter_package};
use oblikovati_session::files::FileWorkspace;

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
pub(super) enum ActiveCurveModal {
    NewCvCurve(NewCvCurveOptionsWindow),
    NewEditPointCurve(NewEditPointCurveOptionsWindow),
    CurveFillet(CurveFilletOptionsWindow),
    TransformCv(TransformCvOptionsWindow),
    MoveCvNormal(MoveCvNormalOptionsWindow),
    SymmetricModeling(SymmetricModelingOptionsWindow),
}

#[derive(cucumber::World)]
pub(super) struct CurvesCvSymmetryWorld {
    pub owner: TestDesktopOwner,
    pub selected_count: usize,
    pub active_modal: Option<ActiveCurveModal>,
    pub fixture_curves: Vec<NurbsCurve3D>,

    // New CV Curve & New Edit Point Curve state
    pub cv_curve_active: bool,
    pub cv_curve_target_degree: usize,
    pub cv_curve_progressive: bool,
    pub cv_curve_placed_cvs: Vec<[f64; 3]>,
    pub cv_curves: Vec<NurbsCurve3D>,
    pub cv_curve_in_progress: Option<NurbsCurve3D>,
    pub edit_point_active: bool,
    pub edit_points: Vec<[f64; 3]>,
    pub edit_point_curve: Option<NurbsCurve3D>,

    // Curve Fillet state
    pub fillet_line_a: Option<NurbsCurve3D>,
    pub fillet_line_b: Option<NurbsCurve3D>,
    pub fillet_radius_cm: f64,
    pub fillet_section_circular: bool,
    pub fillet_result: Option<CurveFilletResult>,

    // Blend Curve state
    pub blend_active: bool,
    pub blend_curve_a: Option<NurbsCurve3D>,
    pub blend_curve_b: Option<NurbsCurve3D>,
    pub blend_end_a: CurveEnd,
    pub blend_end_b: CurveEnd,
    pub blend_spec: Option<BlendCurveSpec>,
    pub blend_curve: Option<NurbsCurve3D>,
    pub blend_curve_before: Option<NurbsCurve3D>,
    pub blend_single_point_continuity: Option<ContinuityOrder>,

    // Transform CV & Move CV Normal state
    pub cv_patch_before: Option<BrepBodyModel>,
    pub cv_patch_after: Option<BrepBodyModel>,
    pub cv_picked_row: Option<usize>,
    pub cv_picked_list: Vec<(usize, usize)>,
    pub cv_active_index: Option<(usize, usize)>,
    pub cv_trimmed_before: Option<BrepBodyModel>,
    pub cv_trimmed_after: Option<BrepBodyModel>,
    pub cv_trimmed_uv_loop: Option<Vec<[f64; 2]>>,
    pub cv_single_picked: Option<(usize, usize)>,

    // Symmetric Modeling state
    pub sym_plane: SymmetryPlane,
    pub sym_body_before: Option<BrepBodyModel>,
    pub sym_body_after: Option<BrepBodyModel>,
    pub sym_edited_cv: Option<(usize, usize)>,
    pub sym_mirrored_cv: Option<(usize, usize)>,
    pub sym_move_delta_cm: [f64; 3],
    pub sym_centerline_cv: Option<(usize, usize)>,
    // Procedural CV Sculpt history preservation state
    pub cv_sculpt_skin_id: Option<oblikovati_model::feature::FeatureId>,
    pub cv_sculpt_feature_id: Option<oblikovati_model::feature::FeatureId>,
    pub cv_sculpt_sketch1_index: Option<i64>,
    pub cv_sculpt_param_name: Option<String>,
    pub cv_sculpt_width_before: f64,
}

impl std::fmt::Debug for CurvesCvSymmetryWorld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CurvesCvSymmetryWorld")
            .field("selected_count", &self.selected_count)
            .field("active_modal", &self.active_modal)
            .field("cv_curves", &self.cv_curves.len())
            .finish()
    }
}

impl Default for CurvesCvSymmetryWorld {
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
            active_modal: None,
            fixture_curves: Vec::new(),
            cv_curve_active: false,
            cv_curve_target_degree: 3,
            cv_curve_progressive: false,
            cv_curve_placed_cvs: Vec::new(),
            cv_curves: Vec::new(),
            cv_curve_in_progress: None,
            edit_point_active: false,
            edit_points: Vec::new(),
            edit_point_curve: None,
            fillet_line_a: None,
            fillet_line_b: None,
            fillet_radius_cm: 0.5,
            fillet_section_circular: false,
            fillet_result: None,
            blend_active: false,
            blend_curve_a: None,
            blend_curve_b: None,
            blend_end_a: CurveEnd::End,
            blend_end_b: CurveEnd::Start,
            blend_spec: None,
            blend_curve: None,
            blend_curve_before: None,
            blend_single_point_continuity: None,
            cv_patch_before: None,
            cv_patch_after: None,
            cv_picked_row: None,
            cv_picked_list: Vec::new(),
            cv_active_index: None,
            cv_trimmed_before: None,
            cv_trimmed_after: None,
            cv_trimmed_uv_loop: None,
            cv_single_picked: None,
            sym_plane: SymmetryPlane::world_xz(),
            sym_body_before: None,
            sym_body_after: None,
            sym_edited_cv: None,
            sym_mirrored_cv: None,
            sym_move_delta_cm: [0.0; 3],
            sym_centerline_cv: None,
            cv_sculpt_skin_id: None,
            cv_sculpt_feature_id: None,
            cv_sculpt_sketch1_index: None,
            cv_sculpt_param_name: None,
            cv_sculpt_width_before: 0.0,
        }
    }
}

impl CurvesCvSymmetryWorld {
    pub(super) fn active_doc_id(&self) -> u64 {
        self.owner
            .documents()
            .workspace()
            .active_document()
            .expect("active part document")
    }

    pub(super) fn owner_client_call<R: Send + 'static>(
        &mut self,
        call: impl FnOnce(Client<QueuedCaller<TestWake>>) -> R + Send + 'static,
    ) -> R {
        let caller = self.owner.caller();
        let worker = std::thread::spawn(move || call(Client::new(caller)));
        while !worker.is_finished() {
            let _ = self.owner.poll(32);
            std::thread::yield_now();
        }
        worker.join().expect("owner client worker")
    }

    pub(super) fn ensure_owner_part(&mut self) {
        if self
            .owner
            .documents()
            .workspace()
            .active_document()
            .is_none()
        {
            self.owner.create_part_document().expect("create part");
        }
    }

    pub(super) fn surfacing_state(&mut self) -> GuiAdvancedSurfacingState {
        self.owner
            .gui_command_state()
            .expect("gui_command_state")
            .advanced_surfacing
    }

    pub(super) fn start_tool(
        &mut self,
        action: GuiAdvancedSurfacingAction,
        expected: GuiSurfacingToolKind,
    ) {
        self.ensure_owner_part();
        self.owner
            .advanced_surfacing_action_from_gui(action)
            .expect("open surfacing tool");
        assert_eq!(self.surfacing_state().active_surfacing_tool, Some(expected));
    }

    pub(super) fn commit_tool(
        &mut self,
        open_action: Option<GuiAdvancedSurfacingAction>,
        params: &[(&str, f64)],
    ) -> Result<String, String> {
        self.ensure_owner_part();
        if let Some(action) = open_action {
            self.owner.advanced_surfacing_action_from_gui(action)?;
        }
        for &(key, value) in params {
            self.owner.advanced_surfacing_action_from_gui(
                GuiAdvancedSurfacingAction::SetSurfacingToolParam {
                    key: key.to_string(),
                    value,
                },
            )?;
        }
        self.owner.advanced_surfacing_action_from_gui(
            GuiAdvancedSurfacingAction::SetSurfacingPickMode(false),
        )?;
        self.owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::AcceptSurfacingTool)?;
        self.surfacing_ops()
            .pop()
            .map(|(name, _)| name)
            .ok_or_else(|| "no committed surfacing feature found".to_string())
    }

    pub(super) fn surfacing_ops(&self) -> Vec<(String, SurfacingOperation)> {
        let Some(doc_id) = self.owner.documents().workspace().active_document() else {
            return Vec::new();
        };
        self.owner
            .documents()
            .workspace()
            .session(doc_id)
            .unwrap()
            .snapshot()
            .work_geometry
            .features()
            .iter()
            .filter_map(|f| match f.definition() {
                PartFeatureDefinition::Surfacing(def) => {
                    Some((f.name().to_string(), def.operation().clone()))
                }
                _ => None,
            })
            .collect()
    }

    pub(super) fn curved_bicubic_patch() -> NurbsSurfacePatch {
        let mut grid = Vec::with_capacity(4);
        for iu in 0..4 {
            let mut row = Vec::with_capacity(4);
            for iv in 0..4 {
                let x = (iu as f64) * 3.0;
                let y = (iv as f64) * 3.0;
                // Distinct curvature across V so each CV in a U-row has its own local normal.
                let z = 0.04 * (x - 4.5).powi(2) + 0.06 * (y - 4.5).powi(2);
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
        .expect("valid curved bicubic patch")
    }
}

#[given("a part document is open")]
fn given_part_document_open(world: &mut CurvesCvSymmetryWorld) {
    world.owner.create_part_document().expect("create part");
    let state = world.owner.gui_command_state().expect("gui state");
    assert!(
        state.document.is_some(),
        "part document must be active in DesktopOwner"
    );
    assert_eq!(
        advanced_surfacing_ribbon_panels().len(),
        7,
        "Surface ribbon tab must be available directly on Part documents"
    );
}

#[given("the viewport pointer is idle")]
fn given_viewport_pointer_idle(world: &mut CurvesCvSymmetryWorld) {
    assert!(world.owner.active_surfacing_tool().is_none());
}

#[given("no geometry is selected")]
fn given_no_geometry_selected(world: &mut CurvesCvSymmetryWorld) {
    world.selected_count = 0;
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ClearSelection)
        .expect("clear selection");
}

#[given(expr = "a disposable copy of the native fixture {string} is open")]
fn given_disposable_fixture_open(world: &mut CurvesCvSymmetryWorld, rel_path: String) {
    let root = crate::advanced_surfacing_bdd_root::resolve_bdd_root()
        .expect("OBK_BDD_ROOT or MCAD-Scenarios checkout");
    let src = root.join(&rel_path);
    assert!(src.is_file(), "fixture not found: {}", src.display());
    let tmp = std::env::temp_dir().join(format!(
        "obk-bdd-curves-{}-{}.opd",
        std::process::id(),
        src.file_name().unwrap().to_string_lossy()
    ));
    std::fs::copy(&src, &tmp).expect("copy disposable fixture");
    let mut guids = OwnerThreadGuids::default();
    let mut reader = NativePackageReader;
    let prepared =
        read_parameter_package(&tmp, "test", &mut guids, &mut reader).expect("load .opd package");
    let _ = std::fs::remove_file(&tmp);
    let mut curves = Vec::new();
    for feat in prepared.work_geometry.program.features() {
        if let WorkPlaneDefinition::NonParametricBase(npb) = feat.definition() {
            for edge in &npb.recipe().definition.edges {
                if let Some(bs) = edge.curve.bspline.as_ref() {
                    let cps: Vec<[f64; 3]> = bs.poles.iter().map(|p| [p.x, p.y, p.z]).collect();
                    let weights = bs.weights.clone().filter(|w| !w.is_empty());
                    curves.push(
                        NurbsCurve3D::from_explicit(
                            bs.degree as usize,
                            cps,
                            weights,
                            bs.knots.clone(),
                        )
                        .expect("valid bspline curve in fixture"),
                    );
                }
            }
        }
    }
    assert!(
        curves.len() >= 2,
        "expected >= 2 curves in fixture {rel_path}, found {}",
        curves.len()
    );
    world.fixture_curves = curves;
}

fn run_curves_feature(rel_feature: &str, min_steps: usize) {
    let Some(feature_path) = crate::advanced_surfacing_bdd_root::resolve_bdd_feature(rel_feature)
    else {
        eprintln!("skipping {rel_feature}: set OBK_BDD_ROOT to MCAD-Scenarios checkout");
        return;
    };
    let name = rel_feature.to_string();
    std::thread::Builder::new()
        .name(format!("bdd-{name}"))
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            let result = futures::executor::block_on(
                CurvesCvSymmetryWorld::cucumber()
                    .max_concurrent_scenarios(1)
                    .with_writer(writer::Basic::stdout().summarized().normalized())
                    .with_default_cli()
                    .fail_on_skipped_with(|_, _, _| true)
                    .run(feature_path),
            );
            assert_eq!(result.failed_steps(), 0, "failed steps in {name}");
            assert_eq!(result.skipped_steps(), 0, "skipped steps in {name}");
            assert!(
                result.passed_steps() >= min_steps,
                "expected >= {min_steps} passed steps in {name}, got {}",
                result.passed_steps()
            );
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn new_cv_curve_feature_bdd() {
    run_curves_feature(
        "features/advanced-surfacing/new-cv-curve/new-cv-curve.feature",
        18,
    );
}

#[test]
fn new_edit_point_curve_feature_bdd() {
    run_curves_feature(
        "features/advanced-surfacing/new-edit-point-curve/new-edit-point-curve.feature",
        15,
    );
}

#[test]
fn curve_fillet_feature_bdd() {
    run_curves_feature(
        "features/advanced-surfacing/curve-fillet/curve-fillet.feature",
        15,
    );
}

#[test]
fn blend_curve_feature_bdd() {
    run_curves_feature(
        "features/advanced-surfacing/blend-curve/blend-curve.feature",
        16,
    );
}

#[test]
fn transform_cv_feature_bdd() {
    run_curves_feature(
        "features/advanced-surfacing/transform-cv/transform-cv.feature",
        21,
    );
}

#[test]
fn move_cv_normal_feature_bdd() {
    run_curves_feature(
        "features/advanced-surfacing/move-cv-normal/move-cv-normal.feature",
        21,
    );
}

#[test]
fn symmetric_modeling_feature_bdd() {
    run_curves_feature(
        "features/advanced-surfacing/symmetric-modeling/symmetric-modeling.feature",
        19,
    );
}
