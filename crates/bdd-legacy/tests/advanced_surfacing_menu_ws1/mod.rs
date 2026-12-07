// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber BDD bindings for all 41 Workspace Menu (Part 1) features (82 scenarios —
//! Delete Menu, Edit Menu, File Menu Checkpoint/Recent/Export/Import; M49 Wave 11-E;
//! Refs #4260, #4261).

mod harness;
mod steps_delete_data;
mod steps_delete_scene;
mod steps_edit_clipboard;
mod steps_edit_hierarchy;
mod steps_file_import;
mod steps_file_mesh_vec;
mod steps_file_session;
mod world;

use cucumber::{World as _, WriterExt as _, given, writer, writer::Stats as _};
use harness::resolve_feature_path;
use oblikovati_head::HeadWork;
use world::MenuWs1World;

#[given("a part document is open")]
fn given_part_document_open(world: &mut MenuWs1World) {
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
    let _ = session.snapshot().work_geometry.features().len();
    let _ = world.owner.gui_command_state().expect("gui command state");
    assert!(world.owner.studio_shell().to_json().is_ok());
}

#[given("the viewport pointer is idle")]
fn given_viewport_pointer_idle(world: &mut MenuWs1World) {
    assert_eq!(
        world.owner.active_surfacing_tool(),
        None,
        "viewport pointer should start idle with no active tool"
    );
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
                MenuWs1World::cucumber()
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

macro_rules! ws1_feature_test {
    ($fn_name:ident, $slug:literal, $min_steps:expr) => {
        #[test]
        fn $fn_name() {
            run_feature_suite(
                concat!(
                    "features/advanced-surfacing/",
                    $slug,
                    "/",
                    $slug,
                    ".feature"
                ),
                $min_steps,
            );
        }
    };
}

// --- Delete Menu (13 features, 26 scenarios) ---
ws1_feature_test!(menu_delete_active_bdd, "menu-delete-active", 11);
ws1_feature_test!(
    menu_delete_animation_channels_bdd,
    "menu-delete-animation-channels",
    10
);
ws1_feature_test!(menu_delete_canvases_bdd, "menu-delete-canvases", 10);
ws1_feature_test!(menu_delete_clean_up_bdd, "menu-delete-clean-up", 10);
ws1_feature_test!(menu_delete_guidelines_bdd, "menu-delete-guidelines", 10);
ws1_feature_test!(menu_delete_history_bdd, "menu-delete-history", 10);
ws1_feature_test!(
    menu_delete_legacy_animation_bdd,
    "menu-delete-legacy-animation",
    10
);
ws1_feature_test!(menu_delete_locators_bdd, "menu-delete-locators", 10);
ws1_feature_test!(menu_delete_metadata_bdd, "menu-delete-metadata", 10);
ws1_feature_test!(menu_delete_model_bdd, "menu-delete-model", 10);
ws1_feature_test!(menu_delete_null_nodes_bdd, "menu-delete-null-nodes", 10);
ws1_feature_test!(
    menu_delete_projective_textures_bdd,
    "menu-delete-projective-textures",
    10
);
ws1_feature_test!(
    menu_delete_static_actions_bdd,
    "menu-delete-static-actions",
    10
);

// --- Edit Menu (12 features, 24 scenarios) ---
ws1_feature_test!(menu_edit_copy_bdd, "menu-edit-copy", 10);
ws1_feature_test!(
    menu_edit_create_selection_set_bdd,
    "menu-edit-create-selection-set",
    10
);
ws1_feature_test!(menu_edit_cut_bdd, "menu-edit-cut", 10);
ws1_feature_test!(
    menu_edit_duplicate_mirror_bdd,
    "menu-edit-duplicate-mirror",
    10
);
ws1_feature_test!(
    menu_edit_duplicate_object_bdd,
    "menu-edit-duplicate-object",
    10
);
ws1_feature_test!(
    menu_edit_expand_instances_bdd,
    "menu-edit-expand-instances",
    10
);
ws1_feature_test!(menu_edit_group_bdd, "menu-edit-group", 10);
ws1_feature_test!(menu_edit_paste_bdd, "menu-edit-paste", 10);
ws1_feature_test!(menu_edit_redo_bdd, "menu-edit-redo", 10);
ws1_feature_test!(menu_edit_reinvoke_last_bdd, "menu-edit-reinvoke-last", 10);
ws1_feature_test!(menu_edit_undo_bdd, "menu-edit-undo", 10);
ws1_feature_test!(menu_edit_ungroup_bdd, "menu-edit-ungroup", 10);

// --- File Menu: Checkpoint, Recent, Export (10 features, 20 scenarios) ---
ws1_feature_test!(menu_file_checkpoint_bdd, "menu-file-checkpoint", 10);
ws1_feature_test!(menu_file_clear_recent_bdd, "menu-file-clear-recent", 10);
ws1_feature_test!(menu_file_export_active_bdd, "menu-file-export-active", 10);
ws1_feature_test!(menu_file_export_canvas_bdd, "menu-file-export-canvas", 10);
ws1_feature_test!(menu_file_export_markup_bdd, "menu-file-export-markup", 10);
ws1_feature_test!(
    menu_file_export_rapid_prototype_bdd,
    "menu-file-export-rapid-prototype",
    10
);
ws1_feature_test!(menu_file_export_slc_bdd, "menu-file-export-slc", 10);
ws1_feature_test!(menu_file_export_subdiv_bdd, "menu-file-export-subdiv", 10);
ws1_feature_test!(
    menu_file_export_vector_curves_bdd,
    "menu-file-export-vector-curves",
    10
);
ws1_feature_test!(menu_file_export_window_bdd, "menu-file-export-window", 10);

// --- File Menu: Image References & Import (6 features, 12 scenarios) ---
ws1_feature_test!(
    menu_file_extract_image_references_bdd,
    "menu-file-extract-image-references",
    10
);
ws1_feature_test!(
    menu_file_image_references_bdd,
    "menu-file-image-references",
    10
);
ws1_feature_test!(menu_file_import_canvas_bdd, "menu-file-import-canvas", 10);
ws1_feature_test!(menu_file_import_cloud_bdd, "menu-file-import-cloud", 10);
ws1_feature_test!(
    menu_file_import_reference_bdd,
    "menu-file-import-reference",
    10
);
ws1_feature_test!(menu_file_import_subdiv_bdd, "menu-file-import-subdiv", 10);
