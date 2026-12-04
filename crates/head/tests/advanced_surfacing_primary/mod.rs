// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber BDD bindings for the 5 Primary Surfaces Class-A feature files
//! (`skin-surface`, `rail-surface`, `square-surface`, `revolve-class-a`, `nurbs-primitives`;
//! Milestone M49 Step 8B, #4251, #4261).

mod harness;
mod steps_primitives;
mod steps_rail;
mod steps_revolve;
mod steps_skin;
mod steps_square;

use cucumber::{World as _, WriterExt as _, given, writer, writer::Stats as _};
use harness::{
    PrimaryDesktopOwner, SilentFactory, SilentObserver, TestExtrudeAccess, TestFiles, TestGuids,
    TestHost, bdd_root, create_doc, default_policy, ensure_owner_part, extract_fixture_geometry,
    new_desktop_owner, wire_call,
};
use oblikovati_api::wire::*;
use oblikovati_automation::{FileHost, PartReplayService};
use oblikovati_gui::GuiAdvancedSurfacingAction;
use oblikovati_head::HeadWork;
use oblikovati_martensite::TransientBrepRegistry;
use oblikovati_model::feature::FeatureId;
use oblikovati_model::surfacing::align_rebuild::SurfaceEdgeContinuityReport;
use oblikovati_model::surfacing::primary_surfaces::{
    NurbsSurfacePatch, PrimitivesOptionWindowState, RevolveOptionWindowState, SkinOptions,
    SquareOptionWindowState,
};
use oblikovati_model::surfacing::{NurbsCurve3D, SymmetryPlane};
use oblikovati_persistence::file_access::MemoryDocumentFiles;
use oblikovati_session::files::FileWorkspace;
use std::path::PathBuf;

#[derive(cucumber::World)]
struct PrimarySurfacingWorld {
    owner: PrimaryDesktopOwner,
    mem_files: MemoryDocumentFiles,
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
    fixture_curves: Vec<NurbsCurve3D>,
    fixture_patches: Vec<NurbsSurfacePatch>,
    // Skin state
    skin_active: bool,
    skin_options: SkinOptions,
    skin_sections: Vec<NurbsCurve3D>,
    skin_second_sections: Vec<NurbsCurve3D>,
    skin_patch: Option<NurbsSurfacePatch>,
    skin_feature_id: Option<FeatureId>,
    // Rail state
    rail_active: bool,
    rail_gen_count_mode: usize,
    rail_count_mode: usize,
    rail_generations: Vec<NurbsCurve3D>,
    rail_curves: Vec<NurbsCurve3D>,
    rail_adjacent_patch: Option<NurbsSurfacePatch>,
    rail_patch: Option<NurbsSurfacePatch>,
    rail_continuity_report: Option<SurfaceEdgeContinuityReport>,
    rail_error: Option<String>,
    // Square state
    square_active: bool,
    square_boundaries: Vec<NurbsCurve3D>,
    square_adj_p1: Option<NurbsSurfacePatch>,
    square_adj_p2: Option<NurbsSurfacePatch>,
    square_patch: Option<NurbsSurfacePatch>,
    square_feature_id: Option<FeatureId>,
    square_continuity_reports: Vec<SurfaceEdgeContinuityReport>,
    square_symmetry_plane: Option<SymmetryPlane>,
    square_error: Option<String>,
    square_options_window: Option<SquareOptionWindowState>,
    // Revolve state
    revolve_profile: Option<NurbsCurve3D>,
    revolve_patch: Option<NurbsSurfacePatch>,
    revolve_error: Option<String>,
    revolve_options_window: Option<RevolveOptionWindowState>,
    // Primitives state
    primitive_patches: Vec<NurbsSurfacePatch>,
    primitive_selected_count: usize,
    primitive_options_window: Option<PrimitivesOptionWindowState>,
}

impl std::fmt::Debug for PrimarySurfacingWorld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrimarySurfacingWorld")
            .field("doc_id", &self.doc_id)
            .field("fixture_curves", &self.fixture_curves.len())
            .field("fixture_patches", &self.fixture_patches.len())
            .finish()
    }
}

impl Default for PrimarySurfacingWorld {
    fn default() -> Self {
        let policy = default_policy();
        let mem_files = MemoryDocumentFiles::default();
        Self {
            owner: new_desktop_owner(),
            files: FileWorkspace::new(SilentObserver, mem_files.clone()),
            mem_files,
            guids: TestGuids(2000),
            replay: PartReplayService::with_policy(policy).unwrap(),
            extrude: TestExtrudeAccess(policy),
            registry: TransientBrepRegistry::new(),
            factory: SilentFactory,
            doc_id: None,
            history_enabled: false,
            pointer_idle: false,
            selected_count: 0,
            fixture_curves: Vec::new(),
            fixture_patches: Vec::new(),
            skin_active: false,
            skin_options: SkinOptions::default(),
            skin_sections: Vec::new(),
            skin_second_sections: Vec::new(),
            skin_patch: None,
            skin_feature_id: None,
            rail_active: false,
            rail_gen_count_mode: 0,
            rail_count_mode: 0,
            rail_generations: Vec::new(),
            rail_curves: Vec::new(),
            rail_adjacent_patch: None,
            rail_patch: None,
            rail_continuity_report: None,
            rail_error: None,
            square_active: false,
            square_boundaries: Vec::new(),
            square_adj_p1: None,
            square_adj_p2: None,
            square_patch: None,
            square_feature_id: None,
            square_continuity_reports: Vec::new(),
            square_symmetry_plane: None,
            square_error: None,
            square_options_window: None,
            revolve_profile: None,
            revolve_patch: None,
            revolve_error: None,
            revolve_options_window: None,
            primitive_patches: Vec::new(),
            primitive_selected_count: 0,
            primitive_options_window: None,
        }
    }
}

impl PrimarySurfacingWorld {
    fn host(&mut self) -> TestHost<'_> {
        FileHost::new(&mut self.files, &mut self.guids, "test")
            .with_observer_factory(&mut self.factory)
            .with_part_topology(&mut self.replay)
            .with_extrusion(&self.extrude)
            .with_transient_brep(&mut self.registry)
    }

    fn doc_id(&self) -> u64 {
        self.doc_id.expect("part document must be open")
    }
}

#[given("the MCAD Software is displaying a part in the class-A surfacing workspace")]
fn given_part_in_class_a_workspace(world: &mut PrimarySurfacingWorld) {
    ensure_owner_part(&mut world.owner);
    let id = {
        let host = world.host();
        create_doc(&host, "part", "class-a-primary-surfacing")
    };
    world.doc_id = Some(id);
}

#[given("construction history is enabled")]
fn given_construction_history_enabled(world: &mut PrimarySurfacingWorld) {
    world.history_enabled = true;
}

#[given("the viewport pointer is idle")]
fn given_viewport_pointer_idle(world: &mut PrimarySurfacingWorld) {
    world.pointer_idle = true;
}

#[given("no geometry is selected")]
fn given_no_geometry_selected(world: &mut PrimarySurfacingWorld) {
    ensure_owner_part(&mut world.owner);
    let _ = world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ClearSelection);
    world.selected_count = 0;
}

#[given(expr = "a disposable copy of the native fixture {string} is open")]
fn given_disposable_fixture_open(world: &mut PrimarySurfacingWorld, rel_path: String) {
    let root = bdd_root().expect("OBK_BDD_ROOT or default MCAD-Scenarios checkout must exist");
    let source = root.join(&rel_path);
    assert!(
        source.is_file(),
        "fixture file not found: {}",
        source.display()
    );
    let bytes = std::fs::read(&source).expect("read native .opd fixture");
    let virtual_path = format!(
        "/disposable/{}",
        source.file_name().unwrap().to_string_lossy()
    );
    world
        .mem_files
        .insert(&virtual_path, bytes)
        .expect("stage disposable fixture copy");
    let opened: DocumentInfo = {
        let host = world.host();
        wire_call(
            &host,
            METHOD_DOCUMENTS_OPEN,
            &OpenDocumentArgs {
                full_document_name: virtual_path,
                visible: true,
                ..Default::default()
            },
        )
        .expect("open disposable .opd fixture")
    };
    world.doc_id = Some(opened.id);
    let snap = world
        .files
        .workspace()
        .session(opened.id)
        .expect("opened fixture session")
        .snapshot();
    let (curves, patches) = extract_fixture_geometry(snap);
    world.fixture_curves = curves;
    world.fixture_patches = patches;
}

fn run_primary_feature(rel_feature: &str, min_steps: usize) {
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
                PrimarySurfacingWorld::cucumber()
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
fn skin_surface_feature_bdd() {
    run_primary_feature(
        "features/advanced-surfacing/skin-surface/skin-surface.feature",
        25,
    );
}

#[test]
fn rail_surface_feature_bdd() {
    run_primary_feature(
        "features/advanced-surfacing/rail-surface/rail-surface.feature",
        25,
    );
}

#[test]
fn square_surface_feature_bdd() {
    run_primary_feature(
        "features/advanced-surfacing/square-surface/square-surface.feature",
        30,
    );
}

#[test]
fn revolve_class_a_feature_bdd() {
    run_primary_feature(
        "features/advanced-surfacing/revolve-class-a/revolve-class-a.feature",
        20,
    );
}

#[test]
fn nurbs_primitives_feature_bdd() {
    run_primary_feature(
        "features/advanced-surfacing/nurbs-primitives/nurbs-primitives.feature",
        20,
    );
}
