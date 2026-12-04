// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber BDD bindings for M49 Wave 10-C: all 39 Surfaces, Fillets, Blends,
//! Flanges & Shells feature files (127 scenarios; #4251, #4252, #4253, #4254, #4261).

mod harness;
mod steps_accel_anim;
mod steps_align_refit_orient;
mod steps_bevel_extrude_sweep;
mod steps_blends_ext;
mod steps_combine_planar;
mod steps_corners_bridge;
mod steps_eval_subd;
mod steps_flanges_seams;
mod steps_modals;
mod steps_offsets_tubes;
mod steps_shells;
mod steps_surface_edit;
mod world;

use cucumber::{World as _, WriterExt as _, given, writer, writer::Stats as _};
use harness::{bdd_root, create_doc, ensure_owner_part, extract_fixture_geometry, wire_call};
use oblikovati_api::wire::*;
use oblikovati_gui::GuiAdvancedSurfacingAction;
use oblikovati_head::HeadWork;
use std::path::PathBuf;
use world::SurfacesExtWorld;

#[given("the MCAD Software is displaying a part in the class-A surfacing workspace")]
fn given_part_in_class_a_workspace(world: &mut SurfacesExtWorld) {
    ensure_owner_part(&mut world.session.owner);
    let id = {
        let host = world.session.host();
        create_doc(&host, "part", "class-a-surfaces-ext")
    };
    world.doc_id = Some(id);
}

#[given("construction history is enabled")]
fn given_construction_history_enabled(world: &mut SurfacesExtWorld) {
    world.history_enabled = true;
}

#[given("the viewport pointer is idle")]
fn given_viewport_pointer_idle(world: &mut SurfacesExtWorld) {
    world.pointer_idle = true;
}

#[given("no geometry is selected")]
fn given_no_geometry_selected(world: &mut SurfacesExtWorld) {
    ensure_owner_part(&mut world.session.owner);
    let _ = world
        .session
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ClearSelection);
    world.selected_count = 0;
}

#[given(regex = r#"^a disposable copy of the native fixture "([^"]+)" is open(.*)$"#)]
fn given_disposable_fixture_open(world: &mut SurfacesExtWorld, rel_path: String, _suffix: String) {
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
        .session
        .mem_files
        .insert(&virtual_path, bytes)
        .expect("stage disposable fixture copy");
    let opened: DocumentInfo = {
        let host = world.session.host();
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
        .session
        .files
        .workspace()
        .session(opened.id)
        .expect("opened fixture session")
        .snapshot();
    let (curves, patches) = extract_fixture_geometry(snap);
    world.fixture_curves = curves;
    world.fixture_patches = patches;
}

fn run_surfaces_ext_feature(rel_feature: &str, min_steps: usize) {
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
                SurfacesExtWorld::cucumber()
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

macro_rules! surfaces_ext_bdd_test {
    ($fn_name:ident, $dir:literal, $min_steps:literal) => {
        #[test]
        fn $fn_name() {
            run_surfaces_ext_feature(
                concat!("features/advanced-surfacing/", $dir, "/", $dir, ".feature"),
                $min_steps,
            );
        }
    };
}

surfaces_ext_bdd_test!(accelerated_surface_bdd, "accelerated-surface", 20);
surfaces_ext_bdd_test!(align_legacy_bdd, "align-legacy", 10);
surfaces_ext_bdd_test!(animation_sweep_bdd, "animation-sweep", 15);
surfaces_ext_bdd_test!(ball_corner_bdd, "ball-corner", 10);
surfaces_ext_bdd_test!(bevel_bdd, "bevel", 10);
surfaces_ext_bdd_test!(bridge_fillet_bdd, "bridge-fillet", 12);
surfaces_ext_bdd_test!(combine_surfaces_bdd, "combine-surfaces", 15);
surfaces_ext_bdd_test!(corner_blend_bdd, "corner-blend", 12);
surfaces_ext_bdd_test!(extrude_legacy_bdd, "extrude-legacy", 12);
surfaces_ext_bdd_test!(fillet_flange_bdd, "fillet-flange", 10);
surfaces_ext_bdd_test!(freeform_blend_bdd, "freeform-blend", 18);
surfaces_ext_bdd_test!(insert_isoparm_bdd, "insert-isoparm", 7);
surfaces_ext_bdd_test!(intersect_surfaces_bdd, "intersect-surfaces", 10);
surfaces_ext_bdd_test!(multi_edge_blend_bdd, "multi-edge-blend", 12);
surfaces_ext_bdd_test!(multi_surface_draft_bdd, "multi-surface-draft", 10);
surfaces_ext_bdd_test!(panel_gap_bdd, "panel-gap", 10);
surfaces_ext_bdd_test!(planarize_hull_bdd, "planarize-hull", 10);
surfaces_ext_bdd_test!(profile_blend_bdd, "profile-blend", 12);
surfaces_ext_bdd_test!(profile_sweep_bdd, "profile-sweep", 12);
surfaces_ext_bdd_test!(refit_surfaces_bdd, "refit-surfaces", 6);
surfaces_ext_bdd_test!(reverse_surface_uv_bdd, "reverse-surface-uv", 6);
surfaces_ext_bdd_test!(round_bdd, "round", 15);
surfaces_ext_bdd_test!(
    set_geometric_surface_orientation_bdd,
    "set-geometric-surface-orientation",
    6
);
surfaces_ext_bdd_test!(set_planar_bdd, "set-planar", 10);
surfaces_ext_bdd_test!(
    set_visual_surface_orientation_bdd,
    "set-visual-surface-orientation",
    6
);
surfaces_ext_bdd_test!(shell_intersect_bdd, "shell-intersect", 6);
surfaces_ext_bdd_test!(shell_stitch_bdd, "shell-stitch", 9);
surfaces_ext_bdd_test!(shell_subtract_bdd, "shell-subtract", 6);
surfaces_ext_bdd_test!(shell_union_bdd, "shell-union", 6);
surfaces_ext_bdd_test!(shell_unstitch_bdd, "shell-unstitch", 10);
surfaces_ext_bdd_test!(stitch_and_seam_bdd, "stitch-and-seam", 9);
surfaces_ext_bdd_test!(surface_continuity_check_bdd, "surface-continuity-check", 10);
surfaces_ext_bdd_test!(surface_from_subdiv_bdd, "surface-from-subdiv", 10);
surfaces_ext_bdd_test!(surface_offset_advanced_bdd, "surface-offset-advanced", 12);
surfaces_ext_bdd_test!(
    surface_to_surface_deviation_bdd,
    "surface-to-surface-deviation",
    9
);
surfaces_ext_bdd_test!(trim_convert_bdd, "trim-convert", 9);
surfaces_ext_bdd_test!(tube_flange_bdd, "tube-flange", 10);
surfaces_ext_bdd_test!(tubular_offset_bdd, "tubular-offset", 10);
surfaces_ext_bdd_test!(
    unify_surface_orientation_bdd,
    "unify-surface-orientation",
    6
);
