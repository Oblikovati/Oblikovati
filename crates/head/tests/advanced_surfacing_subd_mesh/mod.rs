// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber BDD bindings for the 5 SubD & Hybrid Mesh Class-A feature files
//! (`subdiv-extrude`, `subdiv-bridge`, `mesh-hole-fill`, `mesh-smooth`, `mesh-reduce`;
//! Milestone M49 Step 9B, #4257, #4258, #4261).

mod harness;
mod steps_mesh_hole_fill;
mod steps_mesh_reduce;
mod steps_mesh_smooth;
mod steps_subd_bridge;
mod steps_subd_extrude;

use cucumber::{World as _, WriterExt as _, given, then, writer, writer::Stats as _};
use harness::{
    SilentFactory, SilentObserver, SubdMeshDesktopOwner, TestExtrudeAccess, TestFiles, TestGuids,
    TestHost, bdd_root, create_doc, default_policy, ensure_owner_part, new_desktop_owner,
    owner_surfacing_state,
};
use oblikovati_automation::{FileHost, PartReplayService};
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiSurfacingToolKind};
use oblikovati_head::HeadWork;
use oblikovati_martensite::TransientBrepRegistry;
use oblikovati_model::surfacing::mesh::{
    HoleFillReport, MeshHoleFillOptionWindowState, MeshHoleFillQuality, MeshReduceMode,
    MeshReduceOptionWindowState, MeshSmoothOptionWindowState, MeshSmoothSelectionMode,
    TriangleMesh,
};
use oblikovati_model::surfacing::subd::{
    SubdBridgeOptionWindowState, SubdBridgePickType, SubdCage, SubdExtrudeOptionWindowState,
    SubdExtrudePickType,
};
use oblikovati_persistence::file_access::MemoryDocumentFiles;
use oblikovati_session::files::FileWorkspace;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActiveOptionModal {
    SubdExtrude,
    SubdBridge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LocatedMeshTool {
    HoleFill,
    Smooth,
    Reduce,
}

#[derive(cucumber::World)]
struct SubdMeshWorld {
    owner: SubdMeshDesktopOwner,
    files: TestFiles,
    guids: TestGuids,
    replay: PartReplayService,
    extrude: TestExtrudeAccess,
    registry: TransientBrepRegistry,
    factory: SilentFactory,
    doc_id: Option<u64>,
    history_enabled: bool,
    pointer_idle: bool,
    selected_count: usize,
    // SubD Extrude state
    subd_cage: Option<SubdCage>,
    subd_selected_face: Option<usize>,
    subd_extruded: Option<SubdCage>,
    subd_extrude_normal: [f64; 3],
    subd_extrude_orig_face_verts: Vec<[f64; 3]>,
    subd_extrude_options: Option<SubdExtrudeOptionWindowState>,
    // SubD Bridge state
    bridge_cage: Option<SubdCage>,
    bridge_loop_a: Vec<usize>,
    bridge_loop_b: Vec<usize>,
    bridge_result: Option<SubdCage>,
    bridge_error: Option<String>,
    bridge_options: Option<SubdBridgeOptionWindowState>,
    active_modal: Option<ActiveOptionModal>,
    // Mesh Hole Fill state
    hole_mesh: Option<TriangleMesh>,
    hole_fill_report: Option<HoleFillReport>,
    hole_fill_options: Option<MeshHoleFillOptionWindowState>,
    // Mesh Smooth state
    smooth_initial_mesh: Option<TriangleMesh>,
    smooth_current_mesh: Option<TriangleMesh>,
    smooth_applied_iterations: usize,
    smooth_options: Option<MeshSmoothOptionWindowState>,
    // Mesh Reduce state
    reduce_initial_mesh: Option<TriangleMesh>,
    reduce_result_mesh: Option<TriangleMesh>,
    reduce_options: Option<MeshReduceOptionWindowState>,
    located_mesh_tool: Option<LocatedMeshTool>,
}

impl std::fmt::Debug for SubdMeshWorld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SubdMeshWorld")
            .field("doc_id", &self.doc_id)
            .field("active_modal", &self.active_modal)
            .field("located_mesh_tool", &self.located_mesh_tool)
            .finish()
    }
}

impl Default for SubdMeshWorld {
    fn default() -> Self {
        let policy = default_policy();
        let mem_files = MemoryDocumentFiles::default();
        Self {
            owner: new_desktop_owner(),
            files: FileWorkspace::new(SilentObserver, mem_files),
            guids: TestGuids(3000),
            replay: PartReplayService::with_policy(policy).unwrap(),
            extrude: TestExtrudeAccess(policy),
            registry: TransientBrepRegistry::new(),
            factory: SilentFactory,
            doc_id: None,
            history_enabled: false,
            pointer_idle: false,
            selected_count: 0,
            subd_cage: None,
            subd_selected_face: None,
            subd_extruded: None,
            subd_extrude_normal: [0.0, 0.0, 1.0],
            subd_extrude_orig_face_verts: Vec::new(),
            subd_extrude_options: None,
            bridge_cage: None,
            bridge_loop_a: Vec::new(),
            bridge_loop_b: Vec::new(),
            bridge_result: None,
            bridge_error: None,
            bridge_options: None,
            active_modal: None,
            hole_mesh: None,
            hole_fill_report: None,
            hole_fill_options: None,
            smooth_initial_mesh: None,
            smooth_current_mesh: None,
            smooth_applied_iterations: 0,
            smooth_options: None,
            reduce_initial_mesh: None,
            reduce_result_mesh: None,
            reduce_options: None,
            located_mesh_tool: None,
        }
    }
}

impl SubdMeshWorld {
    fn host(&mut self) -> TestHost<'_> {
        FileHost::new(&mut self.files, &mut self.guids, "test")
            .with_observer_factory(&mut self.factory)
            .with_part_topology(&mut self.replay)
            .with_extrusion(&self.extrude)
            .with_transient_brep(&mut self.registry)
    }
}

#[given("the MCAD Software is displaying a part in the class-A surfacing workspace")]
fn given_part_in_class_a_workspace(world: &mut SubdMeshWorld) {
    ensure_owner_part(&mut world.owner);
    let id = {
        let host = world.host();
        create_doc(&host, "part", "class-a-subd-mesh")
    };
    world.doc_id = Some(id);
}

#[given("construction history is enabled")]
fn given_construction_history_enabled(world: &mut SubdMeshWorld) {
    world.history_enabled = true;
}

#[given("the viewport pointer is idle")]
fn given_viewport_pointer_idle(world: &mut SubdMeshWorld) {
    world.pointer_idle = true;
}

#[given("no geometry is selected")]
fn given_no_geometry_selected(world: &mut SubdMeshWorld) {
    ensure_owner_part(&mut world.owner);
    let _ = world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ClearSelection);
    world.selected_count = 0;
}

#[then(expr = "a modal window titled {string} is shown")]
fn then_modal_window_titled(world: &mut SubdMeshWorld, expected_title: String) {
    assert_eq!(
        owner_surfacing_state(&mut world.owner).active_surfacing_tool,
        Some(GuiSurfacingToolKind::SubdSurface)
    );
    match world.active_modal.expect("an option modal must be open") {
        ActiveOptionModal::SubdExtrude => {
            let opts = world.subd_extrude_options.as_ref().expect("extrude opts");
            assert_eq!(opts.title, expected_title);
        }
        ActiveOptionModal::SubdBridge => {
            let opts = world.bridge_options.as_ref().expect("bridge opts");
            assert_eq!(opts.title, expected_title);
        }
    }
}

#[then("it shows these controls with these defaults:")]
fn then_modal_shows_controls(world: &mut SubdMeshWorld, step: &cucumber::gherkin::Step) {
    let doc = step.docstring.as_deref().expect("controls docstring");
    match world.active_modal.expect("an option modal must be open") {
        ActiveOptionModal::SubdExtrude => {
            let opts = world.subd_extrude_options.as_ref().expect("extrude opts");
            assert!(doc.contains("Direction Type: Normal"));
            assert_eq!(opts.direction_type, "Normal");
            assert!(opts.weld_together && !opts.weld_together_enabled);
            assert!(!opts.edges_as_new_bodies && !opts.edges_as_new_bodies_enabled);
            assert_eq!(opts.pick_type, SubdExtrudePickType::CurvesOrSurfaceEdges);
            for choice in SubdExtrudeOptionWindowState::PICK_TYPE_CHOICES {
                assert!(doc.contains(choice), "docstring missing pick type {choice}");
            }
            assert!(!opts.rebuild_curve_enabled);
            assert_eq!(opts.rebuild_divisions, 16);
            assert_eq!(opts.rebuild_mode, "Uniform");
            assert!((opts.rebuild_curvature_bias - 0.0).abs() < 1e-12);
            assert_eq!(SubdExtrudeOptionWindowState::BUTTONS, ["Reset"]);
            assert!(doc.contains(&opts.prompt));
        }
        ActiveOptionModal::SubdBridge => {
            let opts = world.bridge_options.as_ref().expect("bridge opts");
            assert_eq!(opts.pick_type, SubdBridgePickType::Edges);
            for choice in SubdBridgeOptionWindowState::PICK_TYPE_CHOICES {
                assert!(doc.contains(choice), "docstring missing pick type {choice}");
            }
            assert_eq!(opts.divisions, 1);
            assert!(doc.contains("Divisions 1"));
            assert_eq!(SubdBridgeOptionWindowState::BUTTONS, ["Reset"]);
            assert!(doc.contains("Reset"));
        }
    }
}

#[then("its entry and option window match the observed capture:")]
fn then_mesh_palette_entry_matches(world: &mut SubdMeshWorld, step: &cucumber::gherkin::Step) {
    let doc = step.docstring.as_deref().expect("capture docstring");
    match world
        .located_mesh_tool
        .expect("a mesh tool must be located in palette")
    {
        LocatedMeshTool::HoleFill => {
            let opts = world.hole_fill_options.as_ref().expect("hole fill opts");
            assert!(doc.contains(&opts.title));
            assert_eq!(opts.quality, MeshHoleFillQuality::Faired);
            assert!(doc.contains("Quality: Faired"));
            assert_eq!(opts.maximum_hole_size, 150);
            assert!(doc.contains("Maximum Hole Size 150"));
            for btn in MeshHoleFillOptionWindowState::BUTTONS {
                assert!(doc.contains(btn), "docstring missing button {btn}");
            }
            assert!(doc.contains(&opts.prompt));
        }
        LocatedMeshTool::Smooth => {
            let opts = world.smooth_options.as_ref().expect("smooth opts");
            assert!(doc.contains(&opts.title));
            assert!(opts.preserve_features);
            assert!((opts.radius - 5.0).abs() < 1e-12);
            assert!(opts.fix_boundaries);
            assert_eq!(opts.number_of_iterations, 4);
            assert!(!opts.show_deviation_map);
            assert!((opts.greatest_vertex_movement - 0.0).abs() < 1e-12);
            assert!(!opts.restrict_vertex_movement);
            assert_eq!(opts.selection_mode, MeshSmoothSelectionMode::NormalAngle);
            assert!((opts.max_angle_deg - 3.0).abs() < 1e-12);
            for mode in MeshSmoothOptionWindowState::SELECTION_MODES {
                assert!(doc.contains(mode), "docstring missing mode {mode}");
            }
            for btn in MeshSmoothOptionWindowState::VIEWPORT_BUTTONS {
                assert!(doc.contains(btn), "docstring missing button {btn}");
            }
            assert!(doc.contains(&opts.prompt));
        }
        LocatedMeshTool::Reduce => {
            let opts = world.reduce_options.as_ref().expect("reduce opts");
            assert!(doc.contains(&opts.title));
            for stat in MeshReduceOptionWindowState::READ_ONLY_STATS {
                assert!(doc.contains(stat), "docstring missing stat {stat}");
            }
            assert_eq!(opts.mode, MeshReduceMode::ChordalDeviation);
            assert!(doc.contains("Mode: Chordal deviation"));
            assert!((opts.max_deviation - 0.05).abs() < 1e-12);
            assert!(!opts.show_deviation_map);
            assert_eq!(MeshReduceOptionWindowState::VIEWPORT_BUTTONS, ["Reduce"]);
            assert!(doc.contains("Reduce"));
            assert!(doc.contains(&opts.prompt));
        }
    }
}

fn run_subd_mesh_feature(rel_feature: &str, min_steps: usize) {
    let Some(root) = bdd_root() else {
        eprintln!("skipping {rel_feature}: set OBK_BDD_ROOT to MCAD-Scenarios checkout");
        return;
    };
    let feature_path: PathBuf = root.join(rel_feature);
    assert!(
        feature_path.is_file(),
        "feature file missing: {}",
        feature_path.display()
    );
    let name = rel_feature.to_string();
    std::thread::Builder::new()
        .name(format!("bdd-{name}"))
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            let result = futures::executor::block_on(
                SubdMeshWorld::cucumber()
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
fn subdiv_extrude_feature_bdd() {
    run_subd_mesh_feature(
        "features/advanced-surfacing/subdiv-extrude/subdiv-extrude.feature",
        18,
    );
}

#[test]
fn subdiv_bridge_feature_bdd() {
    run_subd_mesh_feature(
        "features/advanced-surfacing/subdiv-bridge/subdiv-bridge.feature",
        18,
    );
}

#[test]
fn mesh_hole_fill_feature_bdd() {
    run_subd_mesh_feature(
        "features/advanced-surfacing/mesh-hole-fill/mesh-hole-fill.feature",
        17,
    );
}

#[test]
fn mesh_smooth_feature_bdd() {
    run_subd_mesh_feature(
        "features/advanced-surfacing/mesh-smooth/mesh-smooth.feature",
        17,
    );
}

#[test]
fn mesh_reduce_feature_bdd() {
    run_subd_mesh_feature(
        "features/advanced-surfacing/mesh-reduce/mesh-reduce.feature",
        17,
    );
}
