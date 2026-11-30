// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::native::{drawn_windows, quick_access_icons};
use cucumber::{World as _, WriterExt as _, writer::Stats as _};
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
pub(super) fn window_geometry(title: &str) -> Option<([f32; 2], [f32; 2])> {
    diagnostics::window_geometry(title)
}
/// Read GUI window bounds; example: `window_occlusions()` before a viewport pixel check.
pub(super) fn window_occlusions() -> Vec<[f32; 4]> {
    diagnostics::window_occlusions()
}
pub(super) fn pointer_pixels(position: [f32; 2]) -> [i32; 2] {
    diagnostics::pointer_pixels(position)
}
/// Locate a visible Quick Access icon; example: `toolbar_icon_center("Parameters")`.
pub(super) fn toolbar_icon_center(label: &str) -> [i32; 2] {
    let center = quick_access_icons::standard_icon_center(label)
        .unwrap_or_else(|| panic!("toolbar icon {label:?}: expected a visible command"));
    diagnostics::pointer_pixels(center)
}
pub(super) fn rendered_label_center(label: &str) -> [i32; 2] {
    let frame = diagnostics::rendered_frame();
    let wanted: String = label.chars().filter(|ch| !ch.is_whitespace()).collect();
    let run = frame
        .runs
        .iter()
        .filter(|run| {
            run.text
                .chars()
                .filter(|ch| !ch.is_whitespace())
                .eq(wanted.chars())
        })
        .min_by(|a, b| a.minimum[1].total_cmp(&b.minimum[1]))
        .map(|run| run.center())
        .or_else(|| quick_access_icons::standard_icon_center(label))
        .unwrap_or_else(|| {
            panic!(
                "label {label:?}: expected visible control in {:?}",
                frame.runs
            )
        });
    diagnostics::pointer_pixels(run)
}
fn tab_label_run<'a>(
    frame: &'a diagnostics::RenderedFrame,
    label: &str,
) -> &'a diagnostics::RenderedRun {
    let (position, size) =
        diagnostics::window_geometry("##open-document-tabs").expect("document tab strip");
    frame
        .runs
        .iter()
        .find(|run| {
            run.text.starts_with(label)
                && (0..2).all(|axis| {
                    run.center()[axis] >= position[axis]
                        && run.center()[axis] < position[axis] + size[axis]
                })
        })
        .unwrap_or_else(|| panic!("tab {label:?}: expected a label in the tab strip"))
}
pub(super) fn tab_label_center(label: &str) -> [i32; 2] {
    let frame = diagnostics::rendered_frame();
    diagnostics::pointer_pixels(tab_label_run(&frame, label).center())
}
pub(super) fn tab_close_mark(label: &str) -> [i32; 2] {
    let frame = diagnostics::rendered_frame();
    let run = tab_label_run(&frame, label);
    let marks: Vec<_> = frame
        .marks
        .iter()
        .filter(|mark| {
            mark.list == run.list
                && mark.position[0] > run.maximum[0]
                && mark.position[0] < run.maximum[0] + 30.
                && mark.position[1] >= run.minimum[1] - 2.
                && mark.position[1] <= run.maximum[1] + 2.
        })
        .collect();
    assert!(
        !marks.is_empty(),
        "tab {label:?}: expected its visible close mark"
    );
    let point = std::array::from_fn(|axis| {
        marks.iter().map(|mark| mark.position[axis]).sum::<f32>() / marks.len() as f32
    });
    diagnostics::pointer_pixels(point)
}
pub(super) fn rendered_label_in_rect(label: &str, min: [f32; 2], max: [f32; 2]) -> [i32; 2] {
    let frame = diagnostics::rendered_frame();
    let run = frame
        .runs
        .iter()
        .find(|run| {
            run.text == label
                && (0..2)
                    .all(|axis| run.center()[axis] >= min[axis] && run.center()[axis] < max[axis])
        })
        .unwrap_or_else(|| {
            panic!(
                "label {label:?}: expected in rectangle {min:?}..{max:?}; found {:?}",
                frame.runs
            )
        });
    diagnostics::pointer_pixels(run.center())
}
pub(super) fn rendered_label_start(label: &str) -> [i32; 2] {
    let wanted: String = label.chars().filter(|ch| !ch.is_whitespace()).collect();
    let frame = diagnostics::rendered_frame();
    let run = frame
        .runs
        .iter()
        .find(|run| {
            run.text
                .chars()
                .filter(|ch| !ch.is_whitespace())
                .collect::<String>()
                .starts_with(&wanted)
        })
        .unwrap_or_else(|| {
            panic!(
                "label {label:?}: expected visible control in {:?}",
                frame.runs
            )
        });
    diagnostics::pointer_pixels([run.minimum[0] + 5., run.center()[1]])
}
pub(super) fn rendered_sketch_row_center() -> [i32; 2] {
    let frame = diagnostics::rendered_frame();
    let rows: Vec<_> = frame
        .runs
        .iter()
        .filter(|run| run.text.contains("[DOF"))
        .collect();
    let [row] = rows.as_slice() else {
        panic!("sketch rows {rows:?}: expected exactly one visible sketch")
    };
    diagnostics::pointer_pixels(row.center())
}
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
#[path = "../drawing/text-note/steps.rs"]
mod drawing_text_note;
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
mod benchmark_paths;
mod benchmark_runner;
use benchmark_paths::{
    feature_root, report_parser_errors, scenario_root, scenario_selected, verify_scenario_source,
};
use benchmark_runner::run_scenarios;
