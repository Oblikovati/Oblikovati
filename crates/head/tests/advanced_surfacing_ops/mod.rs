// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber BDD bindings for 6 core Foundation + Fillet/Trim Advanced Surfacing features
//! (M49 Step 8C; #4248, #4252, #4253, #4261).

mod steps_construction_plane;
mod steps_fillet;
mod steps_fillet_workflow;
mod steps_pick_cv_hull;
mod steps_trim_untrim;

use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use cucumber::{
    World as _, WriterExt as _, gherkin::Step, given, then, writer, writer::Stats as _,
};
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_gui::{
    ConstructionPlaneOptionsWindow, GuiAdvancedSurfacingAction, GuiConstructionPlaneMode,
    GuiUntrimStages, PickCvOptionsWindow, TrimSurfaceOptionsWindow, UntrimOptionsWindow,
};
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_model::feature::non_parametric_base::BrepBodyModel;
use oblikovati_model::surfacing::{
    ConstructionAidRegistry, ConstructionPlaneAid, NurbsCurve3D,
    fillets_blends::{FilletTrimType, SurfaceFilletMode, SurfaceFilletResult, SurfaceFilletSpec},
    primary_surfaces::{NurbsSurfacePatch, primitive_plane},
    trim_extend::CurveOnSurface2D,
};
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
pub(super) enum ActiveOptionModal {
    ConstructionPlane(ConstructionPlaneOptionsWindow),
    PickCv(PickCvOptionsWindow),
    TrimSurface(TrimSurfaceOptionsWindow),
    Untrim(UntrimOptionsWindow),
}

#[derive(cucumber::World)]
pub(super) struct SurfacingOpsWorld {
    pub owner: TestDesktopOwner,
    pub construction_aids: ConstructionAidRegistry,
    pub cplane_mode: GuiConstructionPlaneMode,
    pub last_cplane_points: Vec<[f64; 3]>,
    pub last_cplane: Option<ConstructionPlaneAid>,
    pub active_modal: Option<ActiveOptionModal>,
    pub prompt_line: String,

    // Pick CV / Pick Hull state
    pub patch: Option<NurbsSurfacePatch>,
    pub patch_body: Option<BrepBodyModel>,
    pub picked_cvs: Vec<(usize, usize)>,
    pub picked_curve: Option<NurbsCurve3D>,
    pub picked_curve_cvs: Vec<usize>,

    // Surface Fillet state
    pub fillet_set_a: Option<NurbsSurfacePatch>,
    pub fillet_set_b: Option<NurbsSurfacePatch>,
    pub fillet_cube_faces: Vec<(String, NurbsSurfacePatch)>,
    pub fillet_overlap_chooser: Vec<String>,
    pub fillet_set_a_highlighted: Option<(String, [f64; 3])>,
    pub fillet_set_b_highlighted: Option<(String, [f64; 3])>,
    pub fillet_build_control_available: bool,
    pub fillet_spec: Option<SurfaceFilletSpec>,
    pub fillet_result: Option<SurfaceFilletResult>,
    pub fillet_patch: Option<NurbsSurfacePatch>,
    pub fillet_baseline_patch: Option<NurbsSurfacePatch>,
    pub fillet_contact_width_cm: f64,
    pub fillet_flip_blocked: bool,

    // Trim / Untrim state
    pub trim_cos: Option<CurveOnSurface2D>,
    pub trim_uv_loop: Option<Vec<[f64; 2]>>,
    pub trimmed_body: Option<BrepBodyModel>,
    pub split_body: Option<BrepBodyModel>,
    pub trim_performed: bool,
    pub untrimmed_body: Option<BrepBodyModel>,
    pub trim_stage_count_before: usize,
}

impl std::fmt::Debug for SurfacingOpsWorld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SurfacingOpsWorld")
            .field("prompt_line", &self.prompt_line)
            .field("picked_cvs", &self.picked_cvs)
            .field("active_modal", &self.active_modal)
            .finish()
    }
}

impl Default for SurfacingOpsWorld {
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
            construction_aids: ConstructionAidRegistry::default(),
            cplane_mode: GuiConstructionPlaneMode::View,
            last_cplane_points: Vec::new(),
            last_cplane: None,
            active_modal: None,
            prompt_line: String::new(),
            patch: None,
            patch_body: None,
            picked_cvs: Vec::new(),
            picked_curve: None,
            picked_curve_cvs: Vec::new(),
            fillet_set_a: None,
            fillet_set_b: None,
            fillet_cube_faces: Vec::new(),
            fillet_overlap_chooser: Vec::new(),
            fillet_set_a_highlighted: None,
            fillet_set_b_highlighted: None,
            fillet_build_control_available: false,
            fillet_spec: None,
            fillet_result: None,
            fillet_patch: None,
            fillet_baseline_patch: None,
            fillet_contact_width_cm: 0.0,
            fillet_flip_blocked: false,
            trim_cos: None,
            trim_uv_loop: None,
            trimmed_body: None,
            split_body: None,
            trim_performed: false,
            untrimmed_body: None,
            trim_stage_count_before: 0,
        }
    }
}

impl SurfacingOpsWorld {
    pub(super) fn active_doc_id(&self) -> u64 {
        self.owner
            .documents()
            .workspace()
            .active_document()
            .expect("active part document")
    }

    pub(super) fn default_bicubic_patch() -> NurbsSurfacePatch {
        let mut grid = Vec::with_capacity(4);
        for iu in 0..4 {
            let mut row = Vec::with_capacity(4);
            for iv in 0..4 {
                let u = (iu as f64) * 3.0;
                let v = (iv as f64) * 3.0;
                let z = if (1..=2).contains(&iu) && (1..=2).contains(&iv) {
                    0.5
                } else {
                    0.0
                };
                row.push([u, v, z]);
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

    pub(super) fn default_perpendicular_planes() -> (NurbsSurfacePatch, NurbsSurfacePatch) {
        let plane_a = primitive_plane(
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            10.0,
            10.0,
        )
        .expect("plane A");
        let plane_b = primitive_plane(
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            10.0,
            10.0,
        )
        .expect("plane B");
        (plane_a, plane_b)
    }

    pub(super) fn make_fillet_spec(
        surface_a: NurbsSurfacePatch,
        surface_b: NurbsSurfacePatch,
        mode: SurfaceFilletMode,
        radius_cm: f64,
        trim_type: FilletTrimType,
    ) -> SurfaceFilletSpec {
        let continuity = if mode == SurfaceFilletMode::G2Curvature {
            oblikovati_model::surfacing::ContinuityOrder::G2Curvature
        } else {
            oblikovati_model::surfacing::ContinuityOrder::G1Tangent
        };
        SurfaceFilletSpec {
            surface_a,
            surface_b,
            mode,
            radius: radius_cm,
            radius_law: None,
            form_factor: 1.0,
            continuity,
            trim_type,
            flip_normal_a: false,
            flip_normal_b: true,
            u_samples: 9,
        }
    }
}

#[given("the MCAD Software is displaying a part in the class-A surfacing workspace")]
fn given_part_in_class_a_workspace(world: &mut SurfacingOpsWorld) {
    world.owner.create_part_document().expect("create part");
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetWorkspaceEnabled(true))
        .expect("enable class-A surfacing workspace");
    let state = world.owner.gui_command_state().expect("gui state");
    assert!(state.advanced_surfacing.workspace_enabled);
}

#[given("construction history is enabled")]
fn given_construction_history_enabled(world: &mut SurfacingOpsWorld) {
    let doc_id = world.active_doc_id();
    let _session = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .expect("active part session has construction history");
}

#[given("the viewport pointer is idle")]
fn given_viewport_pointer_idle(world: &mut SurfacingOpsWorld) {
    assert!(world.owner.active_surfacing_tool().is_none());
}

#[given("no geometry is selected")]
fn given_no_geometry_selected(world: &mut SurfacingOpsWorld) {
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ClearSelection)
        .expect("clear selection");
    world.picked_cvs.clear();
    world.picked_curve_cvs.clear();
}

#[then(regex = r#"^a modal window titled "([^"]+)" is shown$"#)]
fn then_modal_window_shown(world: &mut SurfacingOpsWorld, title: String) {
    let actual = match world.active_modal.as_ref().expect("modal window open") {
        ActiveOptionModal::ConstructionPlane(w) => {
            assert!(w.open);
            w.title()
        }
        ActiveOptionModal::PickCv(w) => {
            assert!(w.open);
            w.title()
        }
        ActiveOptionModal::TrimSurface(w) => {
            assert!(w.open);
            w.title()
        }
        ActiveOptionModal::Untrim(w) => {
            assert!(w.open);
            w.title()
        }
    };
    assert_eq!(actual, title);
}

#[then("it shows these controls with these defaults:")]
fn then_modal_shows_controls(world: &mut SurfacingOpsWorld, step: &Step) {
    let doc = step.docstring.as_deref().expect("expected docstring");
    match world.active_modal.as_ref().expect("modal window open") {
        ActiveOptionModal::ConstructionPlane(w) => {
            assert!(w.show_name, "Show Name must default to on");
            assert!(doc.contains("Show Name: on"));
            assert_eq!(w.creation_type, GuiConstructionPlaneMode::View);
            assert_eq!(
                w.creation_type_labels(),
                ["View", "Slice", "3 Pt", "Geom", "World"]
            );
            assert_eq!(w.buttons(), &["Reset", "Cancel", "Go"]);
        }
        ActiveOptionModal::PickCv(w) => {
            assert!(!w.use_lasso, "Use Lasso must default to off");
            assert!(doc.contains("Use Lasso: off"));
            assert_eq!(w.buttons(), &["Reset", "Cancel", "Go"]);
            assert!(doc.contains(w.picking_prompt()));
        }
        ActiveOptionModal::Untrim(w) => {
            assert_eq!(w.untrim_stages, GuiUntrimStages::Last);
            assert!(doc.contains("Untrim Stages: Last (default) or All"));
            assert!(!w.delete_cos_used_in_trim);
            assert!(!w.delete_cos_not_used_in_trim);
            assert!(!w.delete_cos_with_history_enabled);
            assert_eq!(w.buttons(), &["Reset", "Cancel", "Go"]);
        }
        ActiveOptionModal::TrimSurface(w) => {
            assert_eq!(w.buttons(), &["Reset", "Cancel", "Go"]);
        }
    }
}

#[then(regex = r#"^the prompt line reads "([^"]+)"$"#)]
fn then_prompt_line_reads(world: &mut SurfacingOpsWorld, expected: String) {
    assert_eq!(world.prompt_line, expected);
}

pub(super) fn resolve_bdd_root() -> Option<PathBuf> {
    if let Some(root) = std::env::var_os("OBK_BDD_ROOT") {
        let p = PathBuf::from(root);
        assert!(p.is_dir(), "OBK_BDD_ROOT {} does not exist", p.display());
        return Some(p);
    }
    let fallback = PathBuf::from("/mnt/vininas-projects/MCAD-Scenarios");
    fallback.is_dir().then_some(fallback)
}

fn run_feature(rel_path: &'static str, min_steps: usize) {
    let Some(root) = resolve_bdd_root() else {
        eprintln!("skipping {rel_path}: set OBK_BDD_ROOT to MCAD-Scenarios checkout");
        return;
    };
    let feature_path = root.join(rel_path);
    assert!(
        feature_path.is_file(),
        "missing feature file {}",
        feature_path.display()
    );
    let thread_name = format!("bdd-{}", rel_path.replace('/', "-"));
    std::thread::Builder::new()
        .name(thread_name)
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            let result = futures::executor::block_on(
                SurfacingOpsWorld::cucumber()
                    .max_concurrent_scenarios(1)
                    .with_writer(writer::Basic::stdout().summarized().normalized())
                    .with_default_cli()
                    .fail_on_skipped_with(|_, _, _| true)
                    .run(feature_path),
            );
            assert_eq!(result.failed_steps(), 0, "failed steps in {rel_path}");
            assert_eq!(result.skipped_steps(), 0, "skipped steps in {rel_path}");
            assert!(
                result.passed_steps() >= min_steps,
                "expected >= {min_steps} passed steps in {rel_path}, got {}",
                result.passed_steps()
            );
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn construction_plane_bdd_scenarios() {
    run_feature(
        "features/advanced-surfacing/construction-plane/construction-plane.feature",
        18,
    );
}

#[test]
fn pick_cv_bdd_scenarios() {
    run_feature("features/advanced-surfacing/pick-cv/pick-cv.feature", 18);
}

#[test]
fn pick_hull_bdd_scenarios() {
    run_feature(
        "features/advanced-surfacing/pick-hull/pick-hull.feature",
        12,
    );
}

#[test]
fn class_a_surface_fillet_bdd_scenarios() {
    run_feature(
        "features/advanced-surfacing/class-a-surface-fillet/class-a-surface-fillet.feature",
        60,
    );
}

#[test]
fn trim_surface_class_a_bdd_scenarios() {
    run_feature(
        "features/advanced-surfacing/trim-surface-class-a/trim-surface-class-a.feature",
        24,
    );
}

#[test]
fn untrim_bdd_scenarios() {
    run_feature("features/advanced-surfacing/untrim/untrim.feature", 18);
}
