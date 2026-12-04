// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber BDD bindings for `features/advanced-surfacing/integration.feature` (M49 Step 7C, #4261).

mod harness;
mod steps_downstream;
mod steps_drawing_gui;
mod steps_inputs;
mod steps_lifecycle;
mod steps_stitch_section;

use cucumber::{World as _, WriterExt as _, given, writer, writer::Stats as _};
use harness::{
    SilentFactory, SilentObserver, TestExtrudeAccess, TestFiles, TestGuids, TestHost, create_doc,
    default_policy,
};
use oblikovati_automation::{FileHost, PartReplayService};
use oblikovati_martensite::TransientBrepRegistry;
use oblikovati_model::feature::FeatureId;
use oblikovati_model::surfacing::trim_extend::CurveOnSurface2D;
use oblikovati_persistence::file_access::MemoryDocumentFiles;
use oblikovati_session::files::FileWorkspace;
use std::path::PathBuf;

#[derive(cucumber::World)]
struct AdvancedSurfacingWorld {
    files: TestFiles,
    guids: TestGuids,
    replay: PartReplayService,
    extrude: TestExtrudeAccess,
    registry: TransientBrepRegistry,
    factory: SilentFactory,
    doc_id: Option<u64>,
    stitch_refs: Vec<String>,
    stitch_tolerance: String,
    stitch_shared_mid: [f64; 3],
    sketch_index: Option<i64>,
    work_plane_index: Option<i64>,
    projected_ids: Vec<u64>,
    silhouette_ids: Vec<u64>,
    curve_on_surface: Option<CurveOnSurface2D>,
    expected_browser_features: Vec<String>,
    downstream_completed: Vec<&'static str>,
    chain_sketch_index: Option<i64>,
    chain_skin_id: Option<FeatureId>,
    chain_volume_before: f64,
    chain_volume_after: f64,
    lifecycle_skin_id: Option<FeatureId>,
    lifecycle_delete_error: Option<String>,
    lifecycle_deleted_cleanly: bool,
    saved_path: Option<String>,
    drawing_visible_curves: usize,
    assembly_constraint_count: usize,
    overlap_ribbon_action: Option<oblikovati_gui::GuiShellAction>,
    overlap_surfacing_action: Option<oblikovati_gui::GuiShellAction>,
    overlap_dialog_opened_both: bool,
    overlap_feature_name: Option<String>,
}

impl std::fmt::Debug for AdvancedSurfacingWorld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AdvancedSurfacingWorld")
            .field("doc_id", &self.doc_id)
            .field("stitch_refs", &self.stitch_refs)
            .field("expected_browser_features", &self.expected_browser_features)
            .finish()
    }
}

impl Default for AdvancedSurfacingWorld {
    fn default() -> Self {
        let policy = default_policy();
        Self {
            files: FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default()),
            guids: TestGuids(1000),
            replay: PartReplayService::with_policy(policy).unwrap(),
            extrude: TestExtrudeAccess(policy),
            registry: TransientBrepRegistry::new(),
            factory: SilentFactory,
            doc_id: None,
            stitch_refs: Vec::new(),
            stitch_tolerance: "0.01 mm".into(),
            stitch_shared_mid: [10.0, 5.0, 2.0],
            sketch_index: None,
            work_plane_index: None,
            projected_ids: Vec::new(),
            silhouette_ids: Vec::new(),
            curve_on_surface: None,
            expected_browser_features: Vec::new(),
            downstream_completed: Vec::new(),
            chain_sketch_index: None,
            chain_skin_id: None,
            chain_volume_before: 0.0,
            chain_volume_after: 0.0,
            lifecycle_skin_id: None,
            lifecycle_delete_error: None,
            lifecycle_deleted_cleanly: false,
            saved_path: None,
            drawing_visible_curves: 0,
            assembly_constraint_count: 0,
            overlap_ribbon_action: None,
            overlap_surfacing_action: None,
            overlap_dialog_opened_both: false,
            overlap_feature_name: None,
        }
    }
}

impl AdvancedSurfacingWorld {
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

    fn browser_feature_names(&self) -> Vec<String> {
        self.files
            .workspace()
            .session(self.doc_id())
            .expect("active session")
            .snapshot()
            .work_geometry
            .features()
            .iter()
            .map(|f| f.name().to_string())
            .collect()
    }
}

#[given("a part document is open")]
fn given_part_document_open(world: &mut AdvancedSurfacingWorld) {
    let id = {
        let host = world.host();
        create_doc(&host, "part", "advanced-surfacing-integration")
    };
    world.doc_id = Some(id);
}

#[given("the document unit is millimetres")]
fn given_document_unit_mm(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    let _session = world.files.workspace().session(doc_id).expect("session");
}

fn resolve_integration_feature() -> Option<PathBuf> {
    if let Some(root) = std::env::var_os("OBK_BDD_ROOT") {
        let candidate = PathBuf::from(root).join("features/advanced-surfacing/integration.feature");
        assert!(
            candidate.is_file(),
            "OBK_BDD_ROOT is set, but {} does not exist",
            candidate.display()
        );
        return Some(candidate);
    }
    let fallback = PathBuf::from(
        "/mnt/vininas-projects/MCAD-Scenarios/features/advanced-surfacing/integration.feature",
    );
    if fallback.is_file() {
        return Some(fallback);
    }
    None
}

#[test]
fn advanced_surfacing_integration_feature_bdd_scenarios() {
    let Some(feature_path) = resolve_integration_feature() else {
        eprintln!(
            "skipping advanced-surfacing/integration.feature: set OBK_BDD_ROOT to a checkout containing features/advanced-surfacing/integration.feature"
        );
        return;
    };
    std::thread::Builder::new()
        .name("advanced-surfacing-bdd".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            let result = futures::executor::block_on(
                AdvancedSurfacingWorld::cucumber()
                    .max_concurrent_scenarios(1)
                    .with_writer(writer::Basic::stdout().summarized().normalized())
                    .with_default_cli()
                    .fail_on_skipped_with(|_, _, _| true)
                    .run(feature_path),
            );
            assert_eq!(
                result.failed_steps(),
                0,
                "expected 0 failed steps in integration.feature"
            );
            assert_eq!(
                result.skipped_steps(),
                0,
                "expected 0 skipped steps in integration.feature"
            );
            assert!(
                result.passed_steps() >= 48,
                "expected all 12 scenarios (>= 48 steps) to pass, got {}",
                result.passed_steps()
            );
        })
        .unwrap()
        .join()
        .unwrap();
}
