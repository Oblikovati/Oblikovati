// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber BDD bindings for all 16 cross-tool scenarios of
//! `features/advanced-surfacing/integration.feature` (#4248-#4261).

mod harness;
mod owner_harness;
mod steps_downstream;
mod steps_edit_feature;
mod steps_inputs;
mod steps_rename;
mod steps_sculpt_workplane;
mod steps_section_proj;
mod steps_stitch_section;
mod steps_subd_mirror;
mod steps_unified_ux;

use cucumber::{World as _, WriterExt as _, given, writer, writer::Stats as _};
use harness::{
    SilentFactory, SilentObserver, TestExtrudeAccess, TestFiles, TestGuids, TestHost, create_doc,
    default_policy,
};
use oblikovati_automation::{FileHost, PartReplayService};
use oblikovati_gui::GuiShellAction;
use oblikovati_head::HeadWork;
use oblikovati_martensite::TransientBrepRegistry;
use oblikovati_model::feature::FeatureId;
use oblikovati_model::surfacing::{
    NurbsCurve3D, primary_surfaces::NurbsSurfacePatch, subd::SubdCage,
    trim_extend::CurveOnSurface2D,
};
use oblikovati_persistence::file_access::MemoryDocumentFiles;
use oblikovati_session::files::FileWorkspace;
use owner_harness::{IntegrationDesktopOwner, new_desktop_owner};
use std::path::PathBuf;

#[derive(cucumber::World)]
struct AdvancedSurfacingWorld {
    // Automation / FileHost part session
    files: TestFiles,
    guids: TestGuids,
    replay: PartReplayService,
    extrude: TestExtrudeAccess,
    registry: TransientBrepRegistry,
    factory: SilentFactory,
    doc_id: Option<u64>,
    // Live DesktopOwner session for unified UX / Properties / Model Browser / Preview scenarios
    owner: IntegrationDesktopOwner,
    owner_doc_id: Option<u64>,

    // Scenarios 1 & 2: Stitch
    stitch_refs: Vec<String>,
    stitch_tolerance: String,
    stitch_shared_mid: [f64; 3],
    stitch_input_surface_count: usize,

    // Scenario 3: Analytic + NURBS promotion
    analytic_cyl_patch: Option<NurbsSurfacePatch>,
    analytic_skin_patch: Option<NurbsSurfacePatch>,
    analytic_tools_passed: Vec<&'static str>,
    analytic_g1_met: bool,
    analytic_g2_met: bool,

    // Scenario 4: Rename survival
    rename_sketch_idx: Option<i64>,
    rename_width_param: Option<String>,
    rename_skin_id: Option<FeatureId>,
    rename_trim_id: Option<FeatureId>,
    rename_fillet_id: Option<FeatureId>,
    rename_skin_width_before: f64,

    // Scenarios 5, 6, 7: Section, fender rib station, silhouette & COS
    sketch_index: Option<i64>,
    work_plane_index: Option<i64>,
    projected_ids: Vec<u64>,
    silhouette_ids: Vec<u64>,
    curve_on_surface: Option<CurveOnSurface2D>,
    fender_station_before_x: f64,
    fender_rib_feature_name: Option<String>,

    // Scenario 8: Parametric expressions
    expr_skin_id: Option<FeatureId>,
    expr_param_id: Option<u64>,

    // Scenario 9: Overlapping canonical commands & Properties panel
    overlap_pairs: Vec<(GuiShellAction, GuiShellAction)>,
    overlap_pick_gated_ok: bool,
    overlap_dockable_ok: bool,

    // Scenario 10: Model Browser Edit Feature
    edit_skin_id: Option<FeatureId>,
    edit_curve_id: Option<FeatureId>,
    edit_dependent_id: Option<FeatureId>,

    // Scenario 11: Non-destructive CV Sculpt
    sculpt_skin_id: Option<FeatureId>,
    sculpt_feature_id: Option<FeatureId>,
    sculpt_sketch1_idx: Option<i64>,
    sculpt_width_param: Option<String>,

    // Scenario 12: Direct 3-Point Work Plane
    work_plane_feature_id: Option<FeatureId>,
    work_plane_feature_name: Option<String>,

    // Scenario 13: Associative 3D Blend Curve to 2D sketch arc + surface edge
    blend_sketch_idx: Option<i64>,
    blend_arc_radius_param: Option<String>,
    blend_surface_patch: Option<NurbsSurfacePatch>,
    blend_curve_before: Option<NurbsCurve3D>,
    blend_curve_after: Option<NurbsCurve3D>,
    blend_g2_both_ends: bool,

    // Scenario 14: SubD Convert to NURBS -> downstream detailing
    subd_cage: Option<SubdCage>,
    subd_nurbs_patches: Vec<NurbsSurfacePatch>,
    subd_feature_name: Option<String>,

    // Scenario 15: Symmetric Modeling G2 + Mirror & Stitch + Undo
    sym_half_patch: Option<NurbsSurfacePatch>,
    sym_zebra_smooth: bool,
    sym_features_before_mirror: usize,

    // Scenario 16: Downstream solid, assembly, drawing, save/reopen
    downstream_completed: Vec<&'static str>,
    drawing_visible_curves: usize,
    assembly_constraint_count: usize,
    assembly_doc_id: Option<u64>,
    saved_feature_names: Vec<String>,
}

impl std::fmt::Debug for AdvancedSurfacingWorld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AdvancedSurfacingWorld")
            .field("doc_id", &self.doc_id)
            .field("owner_doc_id", &self.owner_doc_id)
            .field("stitch_refs", &self.stitch_refs)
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
            owner: new_desktop_owner(),
            owner_doc_id: None,
            stitch_refs: Vec::new(),
            stitch_tolerance: "0.01 mm".into(),
            stitch_shared_mid: [10.0, 5.0, 2.0],
            stitch_input_surface_count: 0,
            analytic_cyl_patch: None,
            analytic_skin_patch: None,
            analytic_tools_passed: Vec::new(),
            analytic_g1_met: false,
            analytic_g2_met: false,
            rename_sketch_idx: None,
            rename_width_param: None,
            rename_skin_id: None,
            rename_trim_id: None,
            rename_fillet_id: None,
            rename_skin_width_before: 0.0,
            sketch_index: None,
            work_plane_index: None,
            projected_ids: Vec::new(),
            silhouette_ids: Vec::new(),
            curve_on_surface: None,
            fender_station_before_x: 0.0,
            fender_rib_feature_name: None,
            expr_skin_id: None,
            expr_param_id: None,
            overlap_pairs: Vec::new(),
            overlap_pick_gated_ok: false,
            overlap_dockable_ok: false,
            edit_skin_id: None,
            edit_curve_id: None,
            edit_dependent_id: None,
            sculpt_skin_id: None,
            sculpt_feature_id: None,
            sculpt_sketch1_idx: None,
            sculpt_width_param: None,
            work_plane_feature_id: None,
            work_plane_feature_name: None,
            blend_sketch_idx: None,
            blend_arc_radius_param: None,
            blend_surface_patch: None,
            blend_curve_before: None,
            blend_curve_after: None,
            blend_g2_both_ends: false,
            subd_cage: None,
            subd_nurbs_patches: Vec::new(),
            subd_feature_name: None,
            sym_half_patch: None,
            sym_zebra_smooth: false,
            sym_features_before_mirror: 0,
            downstream_completed: Vec::new(),
            drawing_visible_curves: 0,
            assembly_constraint_count: 0,
            assembly_doc_id: None,
            saved_feature_names: Vec::new(),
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

    fn owner_doc_id(&self) -> u64 {
        self.owner_doc_id.expect("owner part document must be open")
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
    world.owner.create_part_document().expect("owner part doc");
    world.owner_doc_id = world.owner.documents().workspace().active_document();
}

#[given("the document unit is millimetres")]
fn given_document_unit_mm(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    let _session = world.files.workspace().session(doc_id).expect("session");
    assert_eq!(
        oblikovati_gui::advanced_surfacing_ribbon_panels().len(),
        7,
        "Surface ribbon tab must always be present on Part documents"
    );
}

fn resolve_integration_feature() -> Option<PathBuf> {
    crate::advanced_surfacing_bdd_root::resolve_bdd_feature(
        "features/advanced-surfacing/integration.feature",
    )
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
                result.passed_steps() >= 80,
                "expected all 16 scenarios (>= 80 steps) to pass, got {}",
                result.passed_steps()
            );
        })
        .unwrap()
        .join()
        .unwrap();
}
