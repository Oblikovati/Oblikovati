// SPDX-License-Identifier: GPL-2.0-only
//! Live headless Cucumber step bindings for `assembly/occurrence-visibility`.
use super::assembly_document_basics::{
    assert_active_occurrence_count, assert_tab_active, assert_viewport_empty, fixture_path, settle,
};
use super::common_occurrence_context_menu::{
    assert_command_checked, choose_popup_command, find_occurrence, set_target_occurrence,
};
use super::*;
use cucumber::{given, then, when};
use std::cell::Cell;

const SINGLE_OCCURRENCE_SRC: &str = "fixtures/cad/single-occurrence.oad";
const SUPPRESSION_TWO_SRC: &str = "fixtures/cad/suppression-two-occurrences.oad";
const EXTRUSION_PART_SRC: &str = "fixtures/cad/extrusion/extrusion-rect-8mm.opd";

thread_local! {
    static BASELINE_TRIANGLES: Cell<usize> = const { Cell::new(0) };
}

pub(super) fn baseline_triangles() -> usize {
    BASELINE_TRIANGLES.with(Cell::get)
}

fn record_baseline_triangles(world: &mut ApplicationWorld) {
    let count = world.app().window.scene_triangles.len();
    assert!(
        count > 0,
        "expected visible assembly scene triangles before toggling visibility"
    );
    let capture = capture_framebuffer(&mut world.app().window.native);
    assert!(
        observe_orientation_solid(&capture).is_some(),
        "expected visible shaded occurrence geometry in assembly viewport"
    );
    BASELINE_TRIANGLES.with(|cell| cell.set(count));
}

fn stage_disposable_single_occurrence(world: &mut ApplicationWorld) -> PathBuf {
    let stage = world.scratch_folder().join("single-occ-visibility");
    let extrusion = stage.join("extrusion");
    fs::create_dir_all(&extrusion).expect("create disposable assembly staging folder");
    let src = fixture_path(SINGLE_OCCURRENCE_SRC);
    let dst = stage.join(src.file_name().expect("fixture file name"));
    fs::copy(&src, &dst).expect("copy assembly fixture");
    fs::copy(
        fixture_path(EXTRUSION_PART_SRC),
        extrusion.join("extrusion-rect-8mm.opd"),
    )
    .expect("copy relative extrusion component");
    dst
}

fn assert_occurrence_shaded_hidden(world: &mut ApplicationWorld, name: &str) {
    assert!(
        !diagnostics::command_popup_open(),
        "expected context menu to be closed"
    );
    let occ = find_occurrence(world, name);
    assert!(
        occ.hidden && !occ.suppressed,
        "expected occurrence {name:?} to be hidden and unsuppressed"
    );
    let visible_count = world
        .state()
        .browser
        .map(|browser| {
            browser
                .occurrences
                .iter()
                .filter(|row| !row.hidden && !row.suppressed)
                .count()
        })
        .unwrap_or(0);
    let current_triangles = world.app().window.scene_triangles.len();
    if visible_count == 0 {
        assert_eq!(
            current_triangles, 0,
            "expected no shaded scene triangles when all occurrences are hidden"
        );
        assert_viewport_empty(world);
    } else {
        let baseline = BASELINE_TRIANGLES.with(Cell::get);
        assert!(
            current_triangles > 0 && (baseline == 0 || current_triangles < baseline),
            "expected hiding {name:?} to remove its shaded geometry (triangles {current_triangles} vs baseline {baseline})"
        );
        let capture = capture_framebuffer(&mut world.app().window.native);
        assert!(
            observe_orientation_solid(&capture).is_some(),
            "expected remaining visible occurrence geometry to stay shaded in viewport"
        );
    }
}

fn assert_occurrence_shaded_visible(world: &mut ApplicationWorld, name: &str) {
    assert!(
        !diagnostics::command_popup_open(),
        "expected context menu to be closed"
    );
    let occ = find_occurrence(world, name);
    assert!(
        !occ.hidden && !occ.suppressed,
        "expected occurrence {name:?} to be visible and unsuppressed"
    );
    assert!(
        !world.app().window.scene_triangles.is_empty(),
        "expected visible shaded scene triangles for {name:?}"
    );
    let capture = capture_framebuffer(&mut world.app().window.native);
    assert!(
        observe_orientation_solid(&capture).is_some(),
        "expected shaded geometry for {name:?} to be visible in viewport"
    );
}

#[given(
    "a disposable working copy of \"fixtures/cad/single-occurrence.oad\" with one visible occurrence is active in the MCAD Software"
)]
fn disposable_single_occurrence_visible_active(world: &mut ApplicationWorld) {
    let path = stage_disposable_single_occurrence(world);
    world.saved_path = Some(path.clone());
    world.open_fixture(&path);
    settle(world);
    world.previous_document = Some(world.active_id());
    assert_tab_active(world, "single-occurrence.oad");
    assert_active_occurrence_count(world, 1);
    let occ = find_occurrence(world, "LayoutComponent:1");
    assert!(
        !occ.hidden && !occ.disabled && !occ.suppressed,
        "expected LayoutComponent:1 to start visible and enabled"
    );
    set_target_occurrence("LayoutComponent:1");
    record_baseline_triangles(world);
}

#[given(
    "the saved assembly fixture \"fixtures/cad/suppression-two-occurrences.oad\" is active in the MCAD Software with two visible overlapping occurrences"
)]
fn saved_two_overlapping_occurrences_visibility_active(world: &mut ApplicationWorld) {
    let path = fixture_path(SUPPRESSION_TWO_SRC);
    world.open_fixture(&path);
    settle(world);
    assert_tab_active(world, "suppression-two-occurrences.oad");
    assert_active_occurrence_count(world, 2);
    for name in ["LayoutComponent:1", "LayoutComponent:2"] {
        let occ = find_occurrence(world, name);
        assert!(
            !occ.hidden && !occ.disabled && !occ.suppressed,
            "expected {name:?} to start visible and enabled"
        );
    }
    set_target_occurrence("LayoutComponent:1");
    record_baseline_triangles(world);
}

#[when("the user clicks Visibility")]
fn user_clicks_visibility(world: &mut ApplicationWorld) {
    choose_popup_command(world, "Visibility");
}

#[then("Visibility is not checked in the context menu")]
#[then("Visibility has no checkmark")]
fn visibility_is_not_checked_in_context_menu(world: &mut ApplicationWorld) {
    assert_command_checked(world, "Visibility", false);
}

#[then(regex = r"^the shaded geometry for ([^\s]+) is hidden in the viewport$")]
fn shaded_geometry_for_occurrence_is_hidden(world: &mut ApplicationWorld, name: String) {
    assert_occurrence_shaded_hidden(world, &name);
}

#[then("its shaded geometry is hidden in the viewport")]
#[then("its shaded geometry remains hidden in the viewport")]
fn its_shaded_geometry_is_hidden(world: &mut ApplicationWorld) {
    assert_occurrence_shaded_hidden(world, "LayoutComponent:1");
}

#[then(regex = r"^the shaded geometry for ([^\s]+) is visible in the viewport$")]
fn shaded_geometry_for_occurrence_is_visible(world: &mut ApplicationWorld, name: String) {
    assert_occurrence_shaded_visible(world, &name);
}

#[then("its shaded geometry is visible in the viewport")]
fn its_shaded_geometry_is_visible(world: &mut ApplicationWorld) {
    assert_occurrence_shaded_visible(world, "LayoutComponent:1");
}

#[then("both occurrence geometries are visible with normal shading")]
fn both_occurrence_geometries_visible_with_normal_shading(world: &mut ApplicationWorld) {
    assert!(
        !diagnostics::command_popup_open(),
        "expected context menu to be closed"
    );
    for name in ["LayoutComponent:1", "LayoutComponent:2"] {
        let occ = find_occurrence(world, name);
        assert!(
            !occ.hidden && !occ.disabled && !occ.suppressed,
            "expected {name:?} to be visible with normal shading"
        );
    }
    let baseline = BASELINE_TRIANGLES.with(Cell::get);
    let current = world.app().window.scene_triangles.len();
    assert!(
        current > 0 && (baseline == 0 || current == baseline),
        "expected both occurrence geometries restored (triangles {current} vs baseline {baseline})"
    );
    let capture = capture_framebuffer(&mut world.app().window.native);
    assert!(
        observe_orientation_solid(&capture).is_some(),
        "expected both occurrence geometries to be visible in viewport"
    );
}
