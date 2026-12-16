// SPDX-License-Identifier: GPL-2.0-only
//! Dedicated black-box Tier-3 BDD test entry points invoked by `cargo test -p oblikovati-bdd`
//! and `cargo xtask bdd {steps,run}` across all six areas against the pinned `MCAD-Scenarios`.

#![allow(unused_crate_dependencies)]

use oblikovati_bdd::{BddArea, run_area_step_diagnostic};
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
use oblikovati_bdd::{
    run_area_feature_scenarios, run_area_feature_scenarios_shard, run_area_scenarios,
};

fn configured_area(default: BddArea) -> BddArea {
    match std::env::var("OBK_BDD_AREA") {
        Ok(raw) if !raw.trim().is_empty() => BddArea::parse(&raw).expect("valid OBK_BDD_AREA"),
        _ => default,
    }
}

#[test]
fn application_step_bindings_cover_selected_source() {
    let area = configured_area(BddArea::Application);
    let report = run_area_step_diagnostic(area).expect("step diagnostic should succeed");
    assert!(
        report.scenario_count >= 1,
        "area {} must contain at least 1 pinned scenario",
        area.as_str()
    );
}

#[test]
fn sketch_step_binding_diagnostic() {
    let report = run_area_step_diagnostic(BddArea::Sketch).expect("sketch step diagnostic");
    assert!(report.scenario_count >= 1);
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
#[test]
fn application_scenarios_use_the_native_window() {
    let area = configured_area(BddArea::Application);
    run_area_scenarios(area).expect("application/selected area black-box BDD scenarios");
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
#[test]
fn sketch_scenarios_use_the_native_window() {
    run_area_scenarios(BddArea::Sketch).expect("sketch black-box BDD scenarios");
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
#[test]
fn solid_model_scenarios_use_the_native_window() {
    run_area_scenarios(BddArea::SolidModel).expect("solid-model black-box BDD scenarios");
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
macro_rules! assembly_feature_test {
    ($fn_name:ident, $feature:literal) => {
        #[test]
        fn $fn_name() {
            run_area_feature_scenarios(BddArea::Assembly, $feature)
                .expect(concat!("assembly black-box BDD: ", $feature));
        }
    };
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
macro_rules! assembly_feature_shard_test {
    ($fn_name:ident, $feature:literal, $idx:literal, $total:literal) => {
        #[test]
        fn $fn_name() {
            run_area_feature_scenarios_shard(BddArea::Assembly, $feature, $idx, $total)
                .expect(concat!("assembly black-box BDD shard: ", $feature));
        }
    };
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod assembly_features {
    use super::*;
    assembly_feature_test!(
        assembly_scenarios_bom,
        "assembly-bill-of-materials/assembly-bill-of-materials.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_browser_tree,
        "assembly-browser-tree/assembly-browser-tree.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_component_copy,
        "assembly-component-copy/assembly-component-copy.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_component_mirror,
        "assembly-component-mirror/assembly-component-mirror.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_component_pattern,
        "assembly-component-pattern/assembly-component-pattern.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_component_placement,
        "assembly-component-placement/assembly-component-placement.feature"
    );
    assembly_feature_shard_test!(
        assembly_scenarios_constraint_dialog_s1,
        "assembly-constraint-dialog/assembly-constraint-dialog.feature",
        0,
        3
    );
    assembly_feature_shard_test!(
        assembly_scenarios_constraint_dialog_s2,
        "assembly-constraint-dialog/assembly-constraint-dialog.feature",
        1,
        3
    );
    assembly_feature_shard_test!(
        assembly_scenarios_constraint_dialog_s3,
        "assembly-constraint-dialog/assembly-constraint-dialog.feature",
        2,
        3
    );
    assembly_feature_test!(
        assembly_scenarios_constraint_set,
        "assembly-constraint-set/assembly-constraint-set.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_document_basics,
        "assembly-document-basics/assembly-document-basics.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_document_creation,
        "assembly-document-creation/assembly-document-creation.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_document_loading,
        "assembly-document-loading/assembly-document-loading.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_document_saving,
        "assembly-document-saving/assembly-document-saving.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_finish,
        "assembly-finish/assembly-finish.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_free_move,
        "assembly-free-move/assembly-free-move.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_in_place,
        "assembly-in-place-component/assembly-in-place-component.feature"
    );
    assembly_feature_shard_test!(
        assembly_scenarios_joint_dialog_s1,
        "assembly-joint-dialog/assembly-joint-dialog.feature",
        0,
        2
    );
    assembly_feature_shard_test!(
        assembly_scenarios_joint_dialog_s2,
        "assembly-joint-dialog/assembly-joint-dialog.feature",
        1,
        2
    );
    assembly_feature_test!(
        assembly_scenarios_root_context_menu,
        "assembly-root-context-menu/assembly-root-context-menu.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_simplify,
        "assembly-simplify/assembly-simplify.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_common_occ_menu,
        "common-occurrence-context-menu/common-occurrence-context-menu.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_rel_conflict,
        "common-relationship-conflict/common-relationship-conflict.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_rel_drive,
        "common-relationship-drive/common-relationship-drive.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_rel_edit,
        "common-relationship-edit/common-relationship-edit.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_rel_other_half,
        "common-relationship-other-half/common-relationship-other-half.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_rel_placement,
        "common-relationship-placement/common-relationship-placement.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_rel_suppression,
        "common-relationship-suppression/common-relationship-suppression.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_rel_visibility,
        "common-relationship-visibility/common-relationship-visibility.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_occ_browser_tree,
        "occurrence-browser-tree/occurrence-browser-tree.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_occ_enabled,
        "occurrence-enabled/occurrence-enabled.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_occ_grounding,
        "occurrence-grounding/occurrence-grounding.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_occ_selection,
        "occurrence-selection/occurrence-selection.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_occ_suppression,
        "occurrence-suppression/occurrence-suppression.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_occ_visibility,
        "occurrence-visibility/occurrence-visibility.feature"
    );
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
macro_rules! drawing_feature_test {
    ($fn_name:ident, $feature:literal) => {
        #[test]
        fn $fn_name() {
            run_area_feature_scenarios(BddArea::Drawing, $feature)
                .expect(concat!("drawing black-box BDD: ", $feature));
        }
    };
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod drawing_features {
    use super::*;
    drawing_feature_test!(drawing_scenarios_sheets, "sheets/sheets.feature");
    drawing_feature_test!(drawing_scenarios_base_view, "base-view/base-view.feature");
    drawing_feature_test!(
        drawing_scenarios_projected_view,
        "projected-view/projected-view.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_auxiliary_view,
        "auxiliary-view/auxiliary-view.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_section_view,
        "section-view/section-view.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_detail_view,
        "detail-view/detail-view.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_break_view,
        "break-view/break-view.feature"
    );
    drawing_feature_test!(drawing_scenarios_break_out, "break-out/break-out.feature");
    drawing_feature_test!(drawing_scenarios_crop_view, "crop-view/crop-view.feature");
    drawing_feature_test!(
        drawing_scenarios_slice_view,
        "slice-view/slice-view.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_overlay_view,
        "overlay-view/overlay-view.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_view_shared,
        "drawing-view-shared/drawing-view-shared.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_general_dimension,
        "general-dimension/general-dimension.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_baseline_dimension,
        "baseline-dimension/baseline-dimension.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_baseline_dimension_set,
        "baseline-dimension-set/baseline-dimension-set.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_ordinate_dimension,
        "ordinate-dimension/ordinate-dimension.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_ordinate_dimension_set,
        "ordinate-dimension-set/ordinate-dimension-set.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_general_table,
        "general-table/general-table.feature"
    );
    drawing_feature_test!(drawing_scenarios_text_note, "text-note/text-note.feature");
    drawing_feature_test!(
        drawing_scenarios_leader_text,
        "leader-text/leader-text.feature"
    );
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
macro_rules! application_feature_test {
    ($fn_name:ident, $feature:literal) => {
        #[test]
        fn $fn_name() {
            run_area_feature_scenarios(BddArea::Application, $feature)
                .expect(concat!("application black-box BDD: ", $feature));
        }
    };
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod application_features {
    use super::*;
    application_feature_test!(
        app_appearance_browser,
        "appearance-browser/appearance-browser.feature"
    );
    application_feature_test!(
        app_appearance_editor,
        "appearance-editor/appearance-editor.feature"
    );
    application_feature_test!(
        app_closing,
        "application-closing/application-closing.feature"
    );
    application_feature_test!(
        app_asset_browser_shared,
        "asset-browser-shared/asset-browser-shared.feature"
    );
    application_feature_test!(
        app_body_properties,
        "body-properties/body-properties.feature"
    );
    application_feature_test!(app_docking_system, "docking-system/docking-system.feature");
    application_feature_test!(
        app_doc_creation_basic,
        "document-creation/document-creation-basic-native.feature"
    );
    application_feature_test!(
        app_doc_creation_cancel,
        "document-creation/document-creation-cancel.feature"
    );
    application_feature_test!(
        app_doc_creation_catalog,
        "document-creation/document-creation-catalog-basics.feature"
    );
    application_feature_test!(
        app_doc_creation_nav,
        "document-creation/document-creation-navigation-native.feature"
    );
    application_feature_test!(
        app_doc_creation_populated,
        "document-creation/document-creation-populated-layout.feature"
    );
    application_feature_test!(
        app_doc_creation_project,
        "document-creation/document-creation-project-dialog.feature"
    );
    application_feature_test!(
        app_doc_creation_template,
        "document-creation/document-creation-template-content.feature"
    );
    application_feature_test!(
        app_doc_creation_restart,
        "document-creation/document-creation-template-restart.feature"
    );
    application_feature_test!(
        app_doc_creation,
        "document-creation/document-creation.feature"
    );
    application_feature_test!(app_doc_opening, "document-opening/document-opening.feature");
    application_feature_test!(app_doc_saving, "document-saving/document-saving.feature");
    application_feature_test!(app_doc_tabs, "document-tabs/document-tabs.feature");
    application_feature_test!(app_file_menu, "file-menu/file-menu.feature");
    application_feature_test!(
        app_home_recent,
        "home-recent-documents/home-recent-documents.feature"
    );
    application_feature_test!(
        app_main_window_frame,
        "main-window-frame/main-window-frame.feature"
    );
    application_feature_test!(
        app_material_browser,
        "material-browser/material-browser.feature"
    );
    application_feature_test!(
        app_material_editor,
        "material-editor/material-editor.feature"
    );
    application_feature_test!(app_model_browser, "model-browser/model-browser.feature");
    application_feature_test!(
        app_object_visibility,
        "object-visibility/object-visibility.feature"
    );
    application_feature_test!(app_project_dialog, "project-dialog/project-dialog.feature");
    application_feature_test!(
        app_quick_access_toolbar,
        "quick-access-toolbar/quick-access-toolbar.feature"
    );
    application_feature_test!(
        app_ribbon_appearance,
        "ribbon-appearance/ribbon-appearance.feature"
    );
    application_feature_test!(
        app_ribbon_cmd_avail,
        "ribbon-command-availability/ribbon-command-availability.feature"
    );
    application_feature_test!(
        app_ribbon_customization,
        "ribbon-customization/ribbon-customization.feature"
    );
    application_feature_test!(app_ribbon_display, "ribbon-display/ribbon-display.feature");
    application_feature_test!(app_ribbon_docking, "ribbon-docking/ribbon-docking.feature");
    application_feature_test!(
        app_ribbon_kbd_nav,
        "ribbon-keyboard-navigation/ribbon-keyboard-navigation.feature"
    );
    application_feature_test!(
        app_ribbon_panel_exp,
        "ribbon-panel-expansion/ribbon-panel-expansion.feature"
    );
    application_feature_test!(
        app_ribbon_panel_vis,
        "ribbon-panel-visibility/ribbon-panel-visibility.feature"
    );
    application_feature_test!(app_section_view, "section-view/section-view.feature");
    application_feature_test!(
        app_view_visibility,
        "view-visibility/view-visibility.feature"
    );
    application_feature_test!(
        app_viewport_selection,
        "viewport-entity-selection/viewport-entity-selection.feature"
    );
    application_feature_test!(
        app_viewport_wheel,
        "viewport-navigation-wheel/viewport-navigation-wheel.feature"
    );
    application_feature_test!(app_viewport_orbit, "viewport-orbit/viewport-orbit.feature");
    application_feature_test!(
        app_viewport_orientation,
        "viewport-orientation/viewport-orientation.feature"
    );
    application_feature_test!(app_viewport_pan, "viewport-pan/viewport-pan.feature");
    application_feature_test!(app_viewport_zoom, "viewport-zoom/viewport-zoom.feature");
    application_feature_test!(
        app_workspace_layout,
        "workspace-layout/workspace-layout.feature"
    );
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
#[test]
fn sketch3d_scenarios_use_the_native_window() {
    run_area_scenarios(BddArea::Sketch3d).expect("sketch3d black-box BDD scenarios");
}
