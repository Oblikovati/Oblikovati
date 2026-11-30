// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::native::{drawn_windows, quick_access_icons};
use cucumber::{
    World as _, WriterExt as _,
    writer::{self, Stats as _},
};
use std::{fmt, fs, path::PathBuf};
mod binding_inventory;
mod capture_only;
#[cfg(target_os = "linux")]
mod cube_os_entry;
#[cfg(target_os = "linux")]
mod desktop_input;
mod diagnostics;
#[cfg(target_os = "linux")]
#[path = "docking-system/steps.rs"]
mod docking_system;
mod document_save_native;
mod documents;
mod gap_runner;
#[cfg(target_os = "linux")]
#[path = "main-window-frame/steps.rs"]
mod main_window_frame;
#[cfg(target_os = "linux")]
mod main_window_frame_accessibility;
#[cfg(target_os = "linux")]
mod main_window_frame_native;
#[cfg(target_os = "linux")]
#[path = "main-window-frame/resize.rs"]
mod main_window_frame_resize;
mod refinements;
mod report_destination;
mod scenario_arguments;
mod scenario_capture;
use scenario_capture::{capture_name, scenario_capture_namespace};
mod scenario_revision;
mod scenario_source;
mod solid_visibility;
pub(super) fn observe_orientation_solid(
    capture: &oblikovati_viewport::ViewportCapture,
) -> Option<([usize; 2], [usize; 2])> {
    solid_visibility::visible_fixture_bounds(capture, &diagnostics::window_occlusions())
}
mod viewport_background;
mod visual_identity;
mod world;
#[cfg(target_os = "linux")]
mod x11_input;
use world::ApplicationWorld;
mod benchmark_helpers;
pub(super) use benchmark_helpers::{
    pointer_pixels, rendered_label_center, rendered_label_in_rect, rendered_label_start,
    rendered_sketch_row_center, tab_close_mark, tab_label_center, toolbar_icon_center,
    window_geometry, window_occlusions,
};
mod appearance_browser_scenarios;
mod appearance_editor_scenarios;
#[path = "application-closing/steps.rs"]
mod application_closing;
#[path = "../assembly/assembly-bill-of-materials/steps.rs"]
mod assembly_bill_of_materials;
#[path = "../assembly/assembly-browser-tree/steps.rs"]
mod assembly_browser_tree;
#[path = "../assembly/assembly-component-copy/steps.rs"]
mod assembly_component_copy;
#[path = "../assembly/assembly-component-mirror/steps.rs"]
mod assembly_component_mirror;
#[path = "../assembly/assembly-component-pattern/steps.rs"]
mod assembly_component_pattern;
#[path = "../assembly/assembly-component-placement/steps.rs"]
mod assembly_component_placement;
#[path = "../assembly/assembly-constraint-dialog/steps.rs"]
mod assembly_constraint_dialog;
#[path = "../assembly/assembly-constraint-set/steps.rs"]
mod assembly_constraint_set;
#[path = "../assembly/assembly-document-basics/steps.rs"]
mod assembly_document_basics;
#[path = "../assembly/assembly-document-creation/steps.rs"]
mod assembly_document_creation;
#[path = "../assembly/assembly-document-loading/steps.rs"]
mod assembly_document_loading;
#[path = "../assembly/assembly-document-saving/steps.rs"]
mod assembly_document_saving;
#[path = "../assembly/assembly-finish/steps.rs"]
mod assembly_finish;
#[path = "../assembly/assembly-free-move/steps.rs"]
mod assembly_free_move;
#[path = "../assembly/assembly-in-place-component/steps.rs"]
mod assembly_in_place_component;
#[path = "../assembly/assembly-joint-dialog/steps.rs"]
mod assembly_joint_dialog;
#[path = "../assembly/assembly-root-context-menu/steps.rs"]
mod assembly_root_context_menu;
#[path = "../assembly/assembly-simplify/steps.rs"]
mod assembly_simplify;
mod asset_browser_shared;
#[path = "body-properties/steps.rs"]
mod body_properties;
#[path = "document-creation/steps.rs"]
mod document_creation;
#[path = "document-opening/steps.rs"]
mod document_opening;
#[path = "document-saving/steps.rs"]
mod document_saving;
#[path = "document-tabs/steps.rs"]
mod document_tabs;
#[path = "../drawing/auxiliary-view/steps.rs"]
mod drawing_auxiliary_view;
#[path = "../drawing/base-view/steps.rs"]
mod drawing_base_view;
#[path = "../drawing/baseline-dimension/steps.rs"]
mod drawing_baseline_dimension;
#[path = "../drawing/baseline-dimension-set/steps.rs"]
mod drawing_baseline_dimension_set;
#[path = "../drawing/break-out/steps.rs"]
mod drawing_break_out;
#[path = "../drawing/break-view/steps.rs"]
mod drawing_break_view;
#[path = "../drawing/crop-view/steps.rs"]
mod drawing_crop_view;
#[path = "../drawing/detail-view/steps.rs"]
mod drawing_detail_view;
#[path = "../drawing/general-dimension/steps.rs"]
mod drawing_general_dimension;
#[path = "../drawing/general-table/steps.rs"]
mod drawing_general_table;
#[path = "../drawing/leader-text/steps.rs"]
mod drawing_leader_text;
#[path = "../drawing/ordinate-dimension/steps.rs"]
mod drawing_ordinate_dimension;
#[path = "../drawing/ordinate-dimension-set/steps.rs"]
mod drawing_ordinate_dimension_set;
#[path = "../drawing/overlay-view/steps.rs"]
mod drawing_overlay_view;
#[path = "../drawing/projected-view/steps.rs"]
mod drawing_projected_view;
#[path = "../drawing/section-view/steps.rs"]
mod drawing_section_view;
#[path = "../drawing/slice-view/steps.rs"]
mod drawing_slice_view;
mod extrude_resume_native;
#[path = "file-menu/steps.rs"]
mod file_menu;
#[path = "home-recent-documents/steps.rs"]
mod home_recent_documents;
#[cfg(target_os = "linux")]
mod linux_dpi;
mod material_browser_scenarios;
#[path = "material-editor/steps.rs"]
mod material_editor;
#[path = "model-browser/steps.rs"]
mod model_browser;
mod object_visibility;
#[cfg(test)]
mod offset_plane_native;
mod offset_plane_overlay;
#[cfg(target_os = "linux")]
mod part_marking_menu;
#[path = "project-dialog/steps.rs"]
mod project_dialog;
#[path = "../solid-model/projection-fixtures/steps.rs"]
mod projection_fixtures;
#[path = "quick-access-toolbar/steps.rs"]
mod quick_access_toolbar;
pub(crate) mod rectangle_visibility;
#[path = "ribbon-appearance/steps.rs"]
mod ribbon_appearance;
#[path = "ribbon-command-availability/steps.rs"]
mod ribbon_command_availability;
#[path = "ribbon-customization/steps.rs"]
mod ribbon_customization;
#[path = "ribbon-display/steps.rs"]
mod ribbon_display;
#[path = "ribbon-docking/steps.rs"]
mod ribbon_docking;
#[path = "ribbon-keyboard-navigation/steps.rs"]
mod ribbon_keyboard_navigation;
#[path = "ribbon-panel-expansion/steps.rs"]
mod ribbon_panel_expansion;
#[path = "ribbon-panel-visibility/steps.rs"]
mod ribbon_panel_visibility;
#[path = "section-view/steps.rs"]
mod section_view;
#[path = "../sketch/benchmark.rs"]
mod sketch;
#[cfg(target_os = "linux")]
#[path = "../sketch3d/arc/steps.rs"]
mod sketch3d_arc;
#[cfg(target_os = "linux")]
#[path = "../sketch3d/bend/steps.rs"]
mod sketch3d_bend;
#[cfg(target_os = "linux")]
#[path = "../sketch3d/coincident/steps.rs"]
mod sketch3d_coincident;
#[cfg(target_os = "linux")]
#[path = "../sketch3d/colinear/steps.rs"]
mod sketch3d_colinear;
#[cfg(target_os = "linux")]
#[path = "../sketch3d/construction/steps.rs"]
mod sketch3d_construction;
#[cfg(target_os = "linux")]
#[path = "../sketch3d/equal/steps.rs"]
mod sketch3d_equal;
#[cfg(target_os = "linux")]
#[path = "../sketch3d/extend/steps.rs"]
mod sketch3d_extend;
#[cfg(target_os = "linux")]
#[path = "../sketch3d/fix/steps.rs"]
mod sketch3d_fix;
#[cfg(target_os = "linux")]
#[path = "../sketch3d/line/steps.rs"]
mod sketch3d_line;
#[cfg(target_os = "linux")]
#[path = "../sketch3d/point/steps.rs"]
mod sketch3d_point;
#[cfg(target_os = "linux")]
#[path = "../sketch3d/split/steps.rs"]
mod sketch3d_split;
#[cfg(target_os = "linux")]
#[path = "../sketch3d/trim/steps.rs"]
mod sketch3d_trim;
#[path = "../solid-model/extrusion/steps.rs"]
mod solid_extrusion;
#[path = "../solid-model/loft/steps.rs"]
mod solid_loft;
#[path = "../solid-model/revolve/steps.rs"]
mod solid_revolve;
#[path = "../solid-model/sweep/steps.rs"]
mod solid_sweep;
#[path = "viewport-entity-selection/steps.rs"]
mod viewport_entity_selection;
#[path = "viewport-navigation-wheel/steps.rs"]
mod viewport_navigation_wheel;
#[path = "viewport-orbit/steps.rs"]
mod viewport_orbit;
#[path = "viewport-orientation/steps.rs"]
mod viewport_orientation;
#[path = "viewport-pan/steps.rs"]
mod viewport_pan;
#[path = "viewport-zoom/steps.rs"]
mod viewport_zoom;
#[path = "workspace-layout/wireframe_ribbon.rs"]
mod wireframe_ribbon;
#[path = "workspace-layout/steps.rs"]
mod workspace_layout;
/// Unoptimized Cucumber futures hold every step on the stack, so the suite outgrows a test
/// thread's default as scenarios arrive. The window and its GUI context live on this one thread.
const SCENARIO_STACK_BYTES: usize = 256 * 1024 * 1024;
#[test]
fn application_scenarios_use_the_native_window() {
    std::thread::Builder::new()
        .name("application-scenarios".into())
        .stack_size(SCENARIO_STACK_BYTES)
        .spawn(|| {
            let configured = std::env::var_os("OBK_BDD_AREA");
            let setting = configured
                .as_deref()
                .map(|value| value.to_str().expect("BDD area: expected UTF-8"));
            let area = scenario_source::selected_area(setting).unwrap();
            let _reports = report_destination::reserve(&world::reports_folder())
                .unwrap_or_else(|error| panic!("{error}"));
            run_scenarios(feature_root(area), |_| true);
        })
        .unwrap()
        .join()
        .unwrap();
}
/// Run one area's features. `OBK_BDD_SCENARIO` narrows a run to matching scenario names.
fn run_scenarios(root: PathBuf, keep_feature: fn(&cucumber::gherkin::Feature) -> bool) {
    let before = scenario_revision::inspect(&root);
    let source = gap_runner::read_sources(&root);
    if std::env::var_os("OBK_BDD_DIAGNOSTIC").is_some() {
        gap_runner::run(&root, keep_feature);
        let after = scenario_revision::inspect(&root);
        let source_changed = source != gap_runner::read_sources(&root);
        scenario_revision::save(
            &world::reports_folder().join("source-revision.json"),
            &before,
            &after,
            source_changed,
        );
        let result = world::reports_folder().join("gap-report.json");
        scenario_revision::require_pinned(&scenario_root(), &[&result]);
        scenario_revision::require_unchanged(&before, &after, source_changed, &[&result]);
        return;
    }
    let reports = world::reports_folder();
    fs::create_dir_all(&reports).unwrap();
    let arguments = scenario_arguments::Capture::default();
    let capture = arguments.clone();
    let capture_root = scenario_root();
    let json = report_destination::create_file(&reports.join("cucumber.json")).unwrap();
    let junit = report_destination::create_file(&reports.join("junit.xml")).unwrap();
    let writer = writer::Basic::stdout()
        .summarized()
        .tee::<ApplicationWorld, _>(writer::Json::for_tee(json))
        .tee::<ApplicationWorld, _>(writer::JUnit::for_tee(junit, 1))
        .normalized();
    let result = futures::executor::block_on(
        ApplicationWorld::cucumber()
            .max_concurrent_scenarios(1)
            .with_writer(writer)
            // After `with_writer`, which resets the CLI: libtest's arguments are not Cucumber's.
            .with_default_cli()
            .fail_on_skipped_with(|_, _, _| true)
            .before(move |feature, rule, scenario, world| {
                let namespace = scenario_capture_namespace(feature, scenario);
                scenario_arguments::record(&capture, &capture_root, feature, rule, scenario);
                let feature_path = feature.path.clone();
                Box::pin(async move {
                    world.set_capture_namespace(namespace);
                    world.scenario_feature_path = feature_path;
                })
            })
            .after(|feature, _, scenario, _, world| {
                let name = capture_name(feature, scenario);
                Box::pin(async move {
                    if let Some(world) = world {
                        world.save_final_capture(&name);
                        world.close();
                    }
                })
            })
            .filter_run(root.clone(), move |feature, rule, scenario| {
                if let Some(reason) = capture_only::reason(feature, rule, scenario) {
                    println!("Not executed ({reason}): {}", scenario.name);
                    return false;
                }
                keep_feature(feature) && scenario_selected(&scenario.name)
            }),
    );
    let after = scenario_revision::inspect(&root);
    scenario_arguments::save(
        &reports.join("scenario-arguments.json"),
        &reports.join("cucumber.json"),
        &arguments,
    );
    let source_changed = source != gap_runner::read_sources(&root);
    scenario_revision::save(
        &reports.join("source-revision.json"),
        &before,
        &after,
        source_changed,
    );
    let cucumber = reports.join("cucumber.json");
    let junit = reports.join("junit.xml");
    let argument_report = reports.join("scenario-arguments.json");
    let results = [
        cucumber.as_path(),
        junit.as_path(),
        argument_report.as_path(),
    ];
    scenario_revision::require_pinned(&scenario_root(), &results);
    scenario_revision::require_unchanged(&before, &after, source_changed, &results);
    if result.execution_has_failed() {
        report_parser_errors(&root);
    }
    assert!(
        !result.execution_has_failed(),
        "scenario benchmark: expected no failed, undefined, or skipped steps"
    );
    assert!(
        result.passed_steps() > 0,
        "scenario benchmark: expected at least one executed scenario"
    );
}
mod benchmark_paths;
use benchmark_paths::{
    feature_root, report_parser_errors, scenario_root, scenario_selected, verify_scenario_source,
};
