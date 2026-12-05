// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber BDD bindings for all 40 Workspace Menu (Part 2) Class-A surfacing
//! features (File I/O, Stage Sets, PDM Vault, Bridges, Shared Views, Image Viewer, and
//! Layer Manager — M49 Wave 11-F; Refs #4260, #4261).

mod steps_file_bridges;
mod steps_file_io;
mod steps_file_stages;
mod steps_layers_create;
mod steps_layers_crud;
mod steps_layers_state;
mod steps_layers_symmetry;
mod steps_pdm;
mod world;

use cucumber::{World as _, WriterExt as _, writer, writer::Stats as _};
use world::{MenuWs2World, resolve_bdd_root};

fn run_ws2_feature(rel_feature: &str, min_steps: usize) {
    let Some(root) = resolve_bdd_root() else {
        eprintln!("skipping {rel_feature}: set OBK_BDD_ROOT to MCAD-Scenarios checkout");
        return;
    };
    let feature_path = root.join(rel_feature);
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
                MenuWs2World::cucumber()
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

macro_rules! ws2_feature_tests {
    ($($fn_name:ident => ($rel:literal, $min:expr)),* $(,)?) => {
        $(
            #[test]
            fn $fn_name() {
                run_ws2_feature(concat!("features/advanced-surfacing/", $rel), $min);
            }
        )*
    };
}

ws2_feature_tests! {
    menu_file_import_bdd => ("menu-file-import/menu-file-import.feature", 18),
    menu_file_increment_save_bdd => ("menu-file-increment-save/menu-file-increment-save.feature", 12),
    menu_file_new_bdd => ("menu-file-new/menu-file-new.feature", 24),
    menu_file_open_stage_set_bdd => ("menu-file-open-stage-set/menu-file-open-stage-set.feature", 12),
    menu_file_open_bdd => ("menu-file-open/menu-file-open.feature", 12),
    menu_file_pdm_check_in_bdd => ("menu-file-pdm-check-in/menu-file-pdm-check-in.feature", 11),
    menu_file_pdm_go_to_vault_bdd => ("menu-file-pdm-go-to-vault/menu-file-pdm-go-to-vault.feature", 12),
    menu_file_pdm_login_bdd => ("menu-file-pdm-login/menu-file-pdm-login.feature", 17),
    menu_file_pdm_logout_bdd => ("menu-file-pdm-logout/menu-file-pdm-logout.feature", 12),
    menu_file_pdm_open_bdd => ("menu-file-pdm-open/menu-file-pdm-open.feature", 12),
    menu_file_pdm_options_bdd => ("menu-file-pdm-options/menu-file-pdm-options.feature", 12),
    menu_file_pdm_undo_checkout_bdd => ("menu-file-pdm-undo-checkout/menu-file-pdm-undo-checkout.feature", 12),
    menu_file_print_bdd => ("menu-file-print/menu-file-print.feature", 12),
    menu_file_save_as_bdd => ("menu-file-save-as/menu-file-save-as.feature", 12),
    menu_file_save_stage_set_as_bdd => ("menu-file-save-stage-set-as/menu-file-save-stage-set-as.feature", 12),
    menu_file_save_bdd => ("menu-file-save/menu-file-save.feature", 12),
    menu_file_send_to_animation_app_bdd => ("menu-file-send-to-animation-app/menu-file-send-to-animation-app.feature", 12),
    menu_file_send_to_visualization_app_bdd => ("menu-file-send-to-visualization-app/menu-file-send-to-visualization-app.feature", 12),
    menu_file_shared_views_bdd => ("menu-file-shared-views/menu-file-shared-views.feature", 12),
    menu_file_show_image_bdd => ("menu-file-show-image/menu-file-show-image.feature", 12),
    menu_layers_assign_bdd => ("menu-layers-assign/menu-layers-assign.feature", 12),
    menu_layers_delete_unused_bdd => ("menu-layers-delete-unused/menu-layers-delete-unused.feature", 12),
    menu_layers_delete_with_contents_bdd => ("menu-layers-delete-with-contents/menu-layers-delete-with-contents.feature", 12),
    menu_layers_delete_bdd => ("menu-layers-delete/menu-layers-delete.feature", 12),
    menu_layers_duplicate_bdd => ("menu-layers-duplicate/menu-layers-duplicate.feature", 12),
    menu_layers_merge_duplicates_bdd => ("menu-layers-merge-duplicates/menu-layers-merge-duplicates.feature", 12),
    menu_layers_new_folder_bdd => ("menu-layers-new-folder/menu-layers-new-folder.feature", 12),
    menu_layers_new_from_selected_bdd => ("menu-layers-new-from-selected/menu-layers-new-from-selected.feature", 12),
    menu_layers_new_bdd => ("menu-layers-new/menu-layers-new.feature", 11),
    menu_layers_pick_objects_bdd => ("menu-layers-pick-objects/menu-layers-pick-objects.feature", 12),
    menu_layers_range_bdd => ("menu-layers-range/menu-layers-range.feature", 11),
    menu_layers_select_bdd => ("menu-layers-select/menu-layers-select.feature", 12),
    menu_layers_set_colors_bdd => ("menu-layers-set-colors/menu-layers-set-colors.feature", 12),
    menu_layers_set_state_bdd => ("menu-layers-set-state/menu-layers-set-state.feature", 12),
    menu_layers_suspend_symmetry_bdd => ("menu-layers-suspend-symmetry/menu-layers-suspend-symmetry.feature", 12),
    menu_layers_symmetry_plane_bdd => ("menu-layers-symmetry-plane/menu-layers-symmetry-plane.feature", 12),
    menu_layers_symmetry_bdd => ("menu-layers-symmetry/menu-layers-symmetry.feature", 12),
    menu_layers_toggle_unused_bdd => ("menu-layers-toggle-unused/menu-layers-toggle-unused.feature", 12),
    menu_layers_undo_assign_bdd => ("menu-layers-undo-assign/menu-layers-undo-assign.feature", 12),
    menu_layers_visibility_bdd => ("menu-layers-visibility/menu-layers-visibility.feature", 12),
}
