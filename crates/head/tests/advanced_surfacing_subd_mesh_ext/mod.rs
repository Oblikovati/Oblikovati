// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber BDD bindings for all 45 extended SubD & Hybrid Mesh feature files
//! (127 scenarios; M49 Wave 10-D; Refs #4257, #4258, #4261).

mod harness;
mod options;
mod options_palette;
mod steps_mesh_ops_a;
mod steps_mesh_ops_b;
mod steps_mesh_ops_c;
mod steps_subd_ops_a;
mod steps_subd_ops_b;
mod steps_subd_ops_c;

use cucumber::{World as _, WriterExt as _, given, writer, writer::Stats as _};
use harness::{
    SilentFactory, SilentObserver, SubdMeshExtDesktopOwner, TestExtrudeAccess, TestFiles,
    TestGuids, TestHost, bdd_root, create_doc, default_policy, ensure_owner_part,
    new_desktop_owner,
};
use oblikovati_automation::{FileHost, PartReplayService};
use oblikovati_gui::GuiAdvancedSurfacingAction;
use oblikovati_head::HeadWork;
use oblikovati_martensite::TransientBrepRegistry;
use oblikovati_model::surfacing::{
    curves::NurbsCurve3D,
    mesh::{MeshFitReport, TriangleMesh},
    primary_surfaces::NurbsSurfacePatch,
    subd::{SubdCage, SubdModelCheckReport},
};
use oblikovati_persistence::file_access::MemoryDocumentFiles;
use oblikovati_session::files::FileWorkspace;
use options::ToolOptionSpec;
use std::path::PathBuf;

#[derive(cucumber::World)]
struct SubdMeshExtWorld {
    pub owner: SubdMeshExtDesktopOwner,
    files: TestFiles,
    guids: TestGuids,
    replay: PartReplayService,
    extrude: TestExtrudeAccess,
    registry: TransientBrepRegistry,
    factory: SilentFactory,
    pub doc_id: Option<u64>,
    pub history_enabled: bool,
    pub pointer_idle: bool,
    pub selected_count: usize,
    pub active_tool_spec: Option<ToolOptionSpec>,
    // Mesh / Scan-fit domain state
    pub meshes: Vec<TriangleMesh>,
    pub result_meshes: Vec<TriangleMesh>,
    pub mesh_curves: Vec<NurbsCurve3D>,
    pub mesh_surfaces: Vec<NurbsSurfacePatch>,
    pub mesh_fit_report: Option<MeshFitReport>,
    pub mesh_warning: Option<String>,
    pub mesh_error: Option<String>,
    pub mesh_residual: Option<f64>,
    pub mesh_selected_tris: Vec<usize>,
    pub mesh_tol: f64,
    pub mesh_flag: bool,
    pub mesh_points_a: Vec<[f64; 3]>,
    pub mesh_points_b: Vec<[f64; 3]>,
    pub mesh_dev_min: f64,
    pub mesh_dev_max: f64,
    pub mesh_comb_count: usize,
    pub mesh_defect_count: usize,
    pub mesh_repaired_count: usize,
    pub mesh_welded_count: usize,
    pub mesh_bridge_counts: (usize, usize),
    // SubD domain state
    pub cages: Vec<SubdCage>,
    pub result_cages: Vec<SubdCage>,
    pub subd_curves: Vec<NurbsCurve3D>,
    pub subd_surfaces: Vec<NurbsSurfacePatch>,
    pub subd_check_report: Option<SubdModelCheckReport>,
    pub subd_error: Option<String>,
    pub subd_crease_weight: f64,
    pub subd_edge: (usize, usize),
    pub subd_hidden_faces: Vec<usize>,
    pub subd_cage_hidden: bool,
    pub subd_picked_cvs: usize,
    pub subd_selected_faces: Vec<usize>,
    pub subd_selected_verts: Vec<usize>,
    pub subd_orig_verts: Vec<[f64; 3]>,
    pub subd_segments: usize,
    pub subd_crown_enabled: bool,
    pub subd_clamped_value: usize,
    pub subd_skipped_count: usize,
    pub subd_confirm_tris: Option<usize>,
    pub subd_lock_ends: bool,
    pub subd_sym_tol: f64,
    pub subd_cut_snap_vertex: Option<[f64; 3]>,
    pub subd_cut_path: Vec<[f64; 3]>,
    pub subd_limit_dev: f64,
    pub subd_star_points_checked: bool,
}

impl std::fmt::Debug for SubdMeshExtWorld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SubdMeshExtWorld")
            .field("doc_id", &self.doc_id)
            .field("meshes", &self.meshes.len())
            .field("cages", &self.cages.len())
            .finish()
    }
}

impl Default for SubdMeshExtWorld {
    fn default() -> Self {
        let policy = default_policy();
        Self {
            owner: new_desktop_owner(),
            files: FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default()),
            guids: TestGuids(4000),
            replay: PartReplayService::with_policy(policy).unwrap(),
            extrude: TestExtrudeAccess(policy),
            registry: TransientBrepRegistry::new(),
            factory: SilentFactory,
            doc_id: None,
            history_enabled: false,
            pointer_idle: false,
            selected_count: 0,
            active_tool_spec: None,
            meshes: Vec::new(),
            result_meshes: Vec::new(),
            mesh_curves: Vec::new(),
            mesh_surfaces: Vec::new(),
            mesh_fit_report: None,
            mesh_warning: None,
            mesh_error: None,
            mesh_residual: None,
            mesh_selected_tris: Vec::new(),
            mesh_tol: 0.5,
            mesh_flag: false,
            mesh_points_a: Vec::new(),
            mesh_points_b: Vec::new(),
            mesh_dev_min: 0.0,
            mesh_dev_max: 0.0,
            mesh_comb_count: 0,
            mesh_defect_count: 0,
            mesh_repaired_count: 0,
            mesh_welded_count: 0,
            mesh_bridge_counts: (0, 0),
            cages: Vec::new(),
            result_cages: Vec::new(),
            subd_curves: Vec::new(),
            subd_surfaces: Vec::new(),
            subd_check_report: None,
            subd_error: None,
            subd_crease_weight: 0.0,
            subd_edge: (0, 1),
            subd_hidden_faces: Vec::new(),
            subd_cage_hidden: false,
            subd_picked_cvs: 0,
            subd_selected_faces: Vec::new(),
            subd_selected_verts: Vec::new(),
            subd_orig_verts: Vec::new(),
            subd_segments: 1,
            subd_crown_enabled: false,
            subd_clamped_value: 0,
            subd_skipped_count: 0,
            subd_confirm_tris: None,
            subd_lock_ends: false,
            subd_sym_tol: 1.0,
            subd_cut_snap_vertex: None,
            subd_cut_path: Vec::new(),
            subd_limit_dev: 0.0,
            subd_star_points_checked: false,
        }
    }
}

impl SubdMeshExtWorld {
    fn host(&mut self) -> TestHost<'_> {
        FileHost::new(&mut self.files, &mut self.guids, "test")
            .with_observer_factory(&mut self.factory)
            .with_part_topology(&mut self.replay)
            .with_extrusion(&self.extrude)
            .with_transient_brep(&mut self.registry)
    }
}

#[given("the MCAD Software is displaying a part in the class-A surfacing workspace")]
fn given_part_in_class_a_workspace(world: &mut SubdMeshExtWorld) {
    ensure_owner_part(&mut world.owner);
    let id = {
        let host = world.host();
        create_doc(&host, "part", "class-a-subd-mesh-ext")
    };
    world.doc_id = Some(id);
}

#[given("construction history is enabled")]
fn given_construction_history_enabled(world: &mut SubdMeshExtWorld) {
    world.history_enabled = true;
}

#[given("the viewport pointer is idle")]
fn given_viewport_pointer_idle(world: &mut SubdMeshExtWorld) {
    world.pointer_idle = true;
}

#[given("no geometry is selected")]
fn given_no_geometry_selected(world: &mut SubdMeshExtWorld) {
    ensure_owner_part(&mut world.owner);
    let _ = world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ClearSelection);
    world.selected_count = 0;
}

const ALL_SUBD_MESH_EXT_FEATURES: &[(&str, usize)] = &[
    (
        "displacement-map-to-mesh/displacement-map-to-mesh.feature",
        3,
    ),
    ("fit-scan/fit-scan.feature", 3),
    ("mesh-boundaries/mesh-boundaries.feature", 2),
    ("mesh-bridge/mesh-bridge.feature", 2),
    ("mesh-collar/mesh-collar.feature", 3),
    ("mesh-cut/mesh-cut.feature", 3),
    ("mesh-edge-reconstruct/mesh-edge-reconstruct.feature", 3),
    (
        "mesh-extract-theoretical-intersection/mesh-extract-theoretical-intersection.feature",
        3,
    ),
    ("mesh-intersect/mesh-intersect.feature", 3),
    ("mesh-merge/mesh-merge.feature", 2),
    ("mesh-offset/mesh-offset.feature", 3),
    ("mesh-patch/mesh-patch.feature", 3),
    ("mesh-positioning/mesh-positioning.feature", 3),
    ("mesh-project-curve/mesh-project-curve.feature", 2),
    ("mesh-project-normal/mesh-project-normal.feature", 2),
    ("mesh-repair/mesh-repair.feature", 3),
    ("mesh-stitch/mesh-stitch.feature", 3),
    ("mesh-subset/mesh-subset.feature", 3),
    (
        "mesh-to-surface-deviation/mesh-to-surface-deviation.feature",
        3,
    ),
    ("mesh-weld-vertices/mesh-weld-vertices.feature", 2),
    ("subdiv-align-to-curve/subdiv-align-to-curve.feature", 3),
    ("subdiv-align-to-surface/subdiv-align-to-surface.feature", 3),
    ("subdiv-bevel/subdiv-bevel.feature", 3),
    ("subdiv-cage-visibility/subdiv-cage-visibility.feature", 3),
    ("subdiv-check-model/subdiv-check-model.feature", 3),
    ("subdiv-crease-edge/subdiv-crease-edge.feature", 3),
    ("subdiv-cut/subdiv-cut.feature", 3),
    ("subdiv-extract/subdiv-extract.feature", 3),
    ("subdiv-fill-hole/subdiv-fill-hole.feature", 3),
    ("subdiv-insert-edge/subdiv-insert-edge.feature", 3),
    ("subdiv-modify-crease/subdiv-modify-crease.feature", 3),
    ("subdiv-planarize-edges/subdiv-planarize-edges.feature", 3),
    ("subdiv-primitives/subdiv-primitives.feature", 3),
    ("subdiv-reform/subdiv-reform.feature", 3),
    ("subdiv-retopo/subdiv-retopo.feature", 3),
    ("subdiv-revolve/subdiv-revolve.feature", 3),
    ("subdiv-smooth/subdiv-smooth.feature", 3),
    ("subdiv-sweep/subdiv-sweep.feature", 3),
    ("subdiv-symmetry-align/subdiv-symmetry-align.feature", 3),
    ("subdiv-thicken/subdiv-thicken.feature", 3),
    ("subdiv-to-mesh/subdiv-to-mesh.feature", 2),
    ("subdiv-uncrease-edge/subdiv-uncrease-edge.feature", 2),
    ("subdiv-unweld-edges/subdiv-unweld-edges.feature", 3),
    ("subdiv-weld/subdiv-weld.feature", 3),
    ("surface-from-mesh/surface-from-mesh.feature", 3),
];

fn run_feature(rel_feature: &str, expected_scenarios: usize) -> (usize, usize) {
    let Some(root) = bdd_root() else {
        eprintln!("skipping {rel_feature}: set OBK_BDD_ROOT to MCAD-Scenarios checkout");
        return (0, 0);
    };
    let feature_path: PathBuf = root.join("features/advanced-surfacing").join(rel_feature);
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
                SubdMeshExtWorld::cucumber()
                    .max_concurrent_scenarios(1)
                    .with_writer(writer::Basic::stdout().summarized().normalized())
                    .with_default_cli()
                    .fail_on_skipped_with(|_, _, _| true)
                    .run(feature_path),
            );
            assert_eq!(result.failed_steps(), 0, "failed steps in {name}");
            assert_eq!(result.skipped_steps(), 0, "skipped steps in {name}");
            assert!(
                result.passed_steps() >= expected_scenarios * 4,
                "expected >= {} passed steps in {name}, got {}",
                expected_scenarios * 4,
                result.passed_steps()
            );
            (expected_scenarios, result.passed_steps())
        })
        .unwrap()
        .join()
        .unwrap()
}

#[test]
fn subd_mesh_ext_all_45_features_bdd() {
    if bdd_root().is_none() {
        eprintln!("skipping subd_mesh_ext_all_45_features_bdd: OBK_BDD_ROOT not set");
        return;
    }
    let mut total_features = 0usize;
    let mut total_scenarios = 0usize;
    let mut total_steps = 0usize;
    for &(rel, expected_scenarios) in ALL_SUBD_MESH_EXT_FEATURES {
        let (scenarios, steps) = run_feature(rel, expected_scenarios);
        total_features += 1;
        total_scenarios += scenarios;
        total_steps += steps;
    }
    assert_eq!(total_features, 45);
    assert_eq!(total_scenarios, 127);
    assert!(
        total_steps >= 500,
        "expected >= 500 steps, got {total_steps}"
    );
    eprintln!(
        "SUBD_MESH_EXT_SUMMARY: features={total_features}/45 scenarios={total_scenarios}/127 steps={total_steps} failed=0 skipped=0"
    );
}
