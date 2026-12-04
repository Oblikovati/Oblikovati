// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber BDD bindings for 6 core Locators / Deviation / Deform / Studio features
//! (Measure Distance, Curve to Curve, Dynamic Section, Lattice Rig, Bend Rig, Turntable —
//! M49 Step 9C; Refs #4256, #4259, #4260, #4261).

mod harness;
mod steps_bend_rig;
mod steps_curve_deviation;
mod steps_dynamic_section;
mod steps_lattice_rig;
mod steps_measure_distance;
mod steps_turntable;

use crate::files::MemoryDocumentFiles;
use cucumber::{
    World as _, WriterExt as _, gherkin::Step, given, then, writer, writer::Stats as _,
};
use harness::{StudioOwner, new_part_owner, open_disposable_fixture, resolve_feature_path};
use oblikovati_gui::{
    BendRigToolbox, CurveToCurveDeviationWindow, DistanceOptionsWindow, GuiAdvancedSurfacingAction,
    GuiMeasureLengthMode, LatticeRigToolbox,
};
use oblikovati_head::HeadWork;
use oblikovati_model::feature::non_parametric_base::BrepBodyModel;
use oblikovati_model::named_view::NamedViewCamera;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::deform::{LatticeFfdBox, SpaceDeformer};
use oblikovati_model::surfacing::locators::{
    DeviationReport, LocatorRegistry, SectionSliceConfig, SurfaceSectionSlice,
};
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_model::surfacing::studio::TurntableAnimationSpec;
use oblikovati_viewport::{SectionClipPlane, ViewportScene};

#[derive(Clone, Debug)]
enum ActiveStudioWindow {
    DistanceOptions(DistanceOptionsWindow),
    LatticeRig(LatticeRigToolbox),
    BendRig(BendRigToolbox),
}

#[derive(cucumber::World)]
struct SurfacingStudioWorld {
    owner: StudioOwner,
    pub files: MemoryDocumentFiles,
    pub patches: Vec<NurbsSurfacePatch>,
    pub curves: Vec<NurbsCurve3D>,
    pub bodies: Vec<BrepBodyModel>,

    // Option windows / floating toolboxes
    pub active_window: Option<ActiveStudioWindow>,
    pub curve_dev_window: Option<CurveToCurveDeviationWindow>,
    pub open_rig_toolboxes: Vec<String>,

    // Measure Distance state
    pub locators: LocatorRegistry,
    pub measure_pt_a: [f64; 3],
    pub measure_pt_b: [f64; 3],
    pub distance_locator_id: Option<String>,
    pub cv_curve: Option<NurbsCurve3D>,
    pub cv_distance_before_cm: f64,

    // Curve to Curve Deviation state
    pub curve_a: Option<NurbsCurve3D>,
    pub curve_b: Option<NurbsCurve3D>,
    pub deviation_report: Option<DeviationReport>,

    // Dynamic Section state
    pub section_config: Option<SectionSliceConfig>,
    pub section_curvature_samples: usize,
    pub section_drag_history: Vec<Vec<SurfaceSectionSlice>>,
    pub section_scene: Option<ViewportScene>,
    pub section_clip_plane: Option<SectionClipPlane>,
    pub section_clipped_scene: Option<ViewportScene>,

    // Lattice Rig state
    pub lattice_patch_original: Option<NurbsSurfacePatch>,
    pub lattice_patch_current: Option<NurbsSurfacePatch>,
    pub lattice_box: Option<LatticeFfdBox>,
    pub lattice_engaged: bool,
    pub lattice_corner_before: [f64; 3],

    // Bend Rig state
    pub bend_strip_original: Option<NurbsSurfacePatch>,
    pub bend_strip_current: Option<NurbsSurfacePatch>,
    pub bend_curve: Option<NurbsCurve3D>,
    pub bend_radius_cm: f64,
    pub bend_deformer: Option<SpaceDeformer>,
    pub bend_toolbox: BendRigToolbox,

    // Turntable state
    pub turntable_spec: Option<TurntableAnimationSpec>,
    pub turntable_base_camera: Option<NamedViewCamera>,
    pub turntable_current_camera: Option<NamedViewCamera>,
    pub turntable_frames: Vec<NamedViewCamera>,
    pub turntable_running: bool,
    pub turntable_restore_position: bool,
}

impl std::fmt::Debug for SurfacingStudioWorld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SurfacingStudioWorld")
            .field("patches", &self.patches.len())
            .field("curves", &self.curves.len())
            .field("active_window", &self.active_window)
            .field("turntable_running", &self.turntable_running)
            .finish()
    }
}

impl Default for SurfacingStudioWorld {
    fn default() -> Self {
        let (owner, files) = new_part_owner();
        Self {
            owner,
            files,
            patches: Vec::new(),
            curves: Vec::new(),
            bodies: Vec::new(),
            active_window: None,
            curve_dev_window: None,
            open_rig_toolboxes: Vec::new(),
            locators: LocatorRegistry::new(),
            measure_pt_a: [0.0; 3],
            measure_pt_b: [0.0; 3],
            distance_locator_id: None,
            cv_curve: None,
            cv_distance_before_cm: 0.0,
            curve_a: None,
            curve_b: None,
            deviation_report: None,
            section_config: None,
            section_curvature_samples: 49,
            section_drag_history: Vec::new(),
            section_scene: None,
            section_clip_plane: None,
            section_clipped_scene: None,
            lattice_patch_original: None,
            lattice_patch_current: None,
            lattice_box: None,
            lattice_engaged: false,
            lattice_corner_before: [0.0; 3],
            bend_strip_original: None,
            bend_strip_current: None,
            bend_curve: None,
            bend_radius_cm: 10.0,
            bend_deformer: None,
            bend_toolbox: BendRigToolbox::default(),
            turntable_spec: None,
            turntable_base_camera: None,
            turntable_current_camera: None,
            turntable_frames: Vec::new(),
            turntable_running: false,
            turntable_restore_position: false,
        }
    }
}

impl SurfacingStudioWorld {
    pub(super) fn load_fixture(&mut self, rel_fixture_path: &str) {
        let loaded = open_disposable_fixture(&mut self.owner, &self.files, rel_fixture_path);
        self.patches = loaded.patches;
        self.curves = loaded.curves;
        self.bodies = loaded.bodies;
    }
}

#[given("the MCAD Software is displaying a part in the class-A surfacing workspace")]
fn given_class_a_workspace(world: &mut SurfacingStudioWorld) {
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
fn given_construction_history_enabled(world: &mut SurfacingStudioWorld) {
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
fn given_viewport_pointer_idle(world: &mut SurfacingStudioWorld) {
    assert_eq!(
        world.owner.active_surfacing_tool(),
        None,
        "viewport pointer should start idle with no active tool"
    );
}

#[given("no geometry is selected")]
fn given_no_geometry_selected(world: &mut SurfacingStudioWorld) {
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ClearSelection)
        .expect("clear selection");
}

#[given(regex = r#"^a disposable copy of the native fixture "([^"]+)" is open$"#)]
fn given_disposable_fixture_open(world: &mut SurfacingStudioWorld, fixture_rel: String) {
    world.load_fixture(&fixture_rel);
}

#[then(regex = r#"^a (?:modal )?window titled "([^"]+)" is shown$"#)]
fn then_window_titled_is_shown(world: &mut SurfacingStudioWorld, title: String) {
    let actual = match world.active_window.as_ref().expect("window must be open") {
        ActiveStudioWindow::DistanceOptions(w) => {
            assert!(w.open);
            w.title()
        }
        ActiveStudioWindow::LatticeRig(w) => {
            assert!(w.open);
            w.title()
        }
        ActiveStudioWindow::BendRig(w) => {
            assert!(w.open);
            w.title()
        }
    };
    assert_eq!(actual, title);
}

#[then("it shows these controls with these defaults:")]
fn then_window_shows_controls(world: &mut SurfacingStudioWorld, step: &Step) {
    let doc = step.docstring.as_deref().expect("expected docstring");
    match world.active_window.as_ref().expect("window must be open") {
        ActiveStudioWindow::DistanceOptions(w) => {
            assert_eq!(w.length_mode, GuiMeasureLengthMode::True);
            assert!(doc.contains("Length: True (default) or Projected"));
            assert!(!w.show_prefix, "Show Prefix must default to off");
            assert!(doc.contains("Show Prefix: off"));
            assert_eq!(w.buttons(), &["Reset", "Cancel", "Go"]);
            assert!(doc.contains("Buttons: Reset, Cancel, Go"));
        }
        ActiveStudioWindow::LatticeRig(w) => {
            assert_eq!(
                w.buttons(),
                &[
                    "Lattice", "engage", "split", "delete", "pivot", "clear", "revert", "commit",
                    "pmask"
                ]
            );
            assert!(!w.has_rig);
            assert_eq!(w.enabled_buttons(), vec!["Lattice", "pmask"]);
            assert_eq!(w.viewport_button(), "Accept Targets");
            assert!(doc.contains(w.viewport_button()));
            assert!(doc.contains(w.prompt()));
        }
        ActiveStudioWindow::BendRig(w) => {
            assert_eq!(
                w.buttons(),
                &["Bend", "axisLi", "revert", "commit", "pmask"]
            );
            assert!(!w.has_rig);
            assert_eq!(w.enabled_buttons(), vec!["Bend", "pmask"]);
            assert_eq!(w.viewport_button(), "Accept Targets");
            assert!(w.stays_open_floating);
            assert!(doc.contains(w.viewport_button()));
            // Verify opening a second rig toolbox keeps both open side-by-side.
            let second = LatticeRigToolbox::open_default();
            assert!(second.open && second.stays_open_floating);
            assert!(world.open_rig_toolboxes.contains(&w.title().to_string()));
        }
    }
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
                SurfacingStudioWorld::cucumber()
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
fn measure_distance_bdd_scenarios() {
    run_feature_suite(
        "features/advanced-surfacing/measure-distance/measure-distance.feature",
        20,
    );
}

#[test]
fn curve_to_curve_deviation_bdd_scenarios() {
    run_feature_suite(
        "features/advanced-surfacing/curve-to-curve-deviation/curve-to-curve-deviation.feature",
        16,
    );
}

#[test]
fn dynamic_section_bdd_scenarios() {
    run_feature_suite(
        "features/advanced-surfacing/dynamic-section/dynamic-section.feature",
        18,
    );
}

#[test]
fn lattice_rig_bdd_scenarios() {
    run_feature_suite(
        "features/advanced-surfacing/lattice-rig/lattice-rig.feature",
        19,
    );
}

#[test]
fn bend_rig_bdd_scenarios() {
    run_feature_suite("features/advanced-surfacing/bend-rig/bend-rig.feature", 19);
}

#[test]
fn menu_anim_turntable_bdd_scenarios() {
    run_feature_suite(
        "features/advanced-surfacing/menu-anim-turntable/menu-anim-turntable.feature",
        12,
    );
}
