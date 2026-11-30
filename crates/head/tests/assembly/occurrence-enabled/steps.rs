// SPDX-License-Identifier: GPL-2.0-only
//! Live headless Cucumber step bindings for `assembly/occurrence-enabled`.
use super::assembly_document_basics::{
    assert_active_occurrence_count, assert_tab_active, fixture_path, settle,
};
use super::common_occurrence_context_menu::{
    assert_command_checked, find_occurrence, occurrence_row_run, open_target_context_menu,
    set_target_occurrence,
};
use super::*;
use cucumber::{given, then, when};
use std::cell::RefCell;

const SINGLE_OCCURRENCE_SRC: &str = "fixtures/cad/single-occurrence.oad";
const SUPPRESSION_TWO_SRC: &str = "fixtures/cad/suppression-two-occurrences.oad";
const EXTRUSION_PART_SRC: &str = "fixtures/cad/extrusion/extrusion-rect-8mm.opd";

thread_local! {
    static NORMAL_CAPTURE: RefCell<Option<oblikovati_viewport::ViewportCapture>> =
        const { RefCell::new(None) };
}

fn capture_viewport(world: &mut ApplicationWorld) -> oblikovati_viewport::ViewportCapture {
    capture_framebuffer(&mut world.app().window.native)
}

fn store_normal_capture(world: &mut ApplicationWorld) {
    let capture = capture_viewport(world);
    assert!(
        observe_orientation_solid(&capture).is_some(),
        "expected visible shaded occurrence geometry in assembly viewport"
    );
    NORMAL_CAPTURE.with(|cell| *cell.borrow_mut() = Some(capture));
}

fn solid_pixels_differ(
    before: &oblikovati_viewport::ViewportCapture,
    after: &oblikovati_viewport::ViewportCapture,
    bounds: ([usize; 2], [usize; 2]),
) -> bool {
    if before.extent != after.extent {
        return true;
    }
    let width = before.extent[0] as usize;
    let ([min_x, min_y], [max_x, max_y]) = bounds;
    let mut changed = 0usize;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let offset = (y * width + x) * 4;
            let a = &before.rgba[offset..offset + 3];
            let b = &after.rgba[offset..offset + 3];
            let diff = a[0].abs_diff(b[0]) as usize
                + a[1].abs_diff(b[1]) as usize
                + a[2].abs_diff(b[2]) as usize;
            if diff > 12 {
                changed += 1;
            }
        }
    }
    changed > 16
}

fn stage_disposable_single_occurrence(world: &mut ApplicationWorld) -> PathBuf {
    let stage = world.scratch_folder().join("single-occ-enabled");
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

fn assert_occurrence_dimmed(world: &mut ApplicationWorld, name: &str) {
    let occ = find_occurrence(world, name);
    assert!(
        !occ.hidden && !occ.suppressed,
        "expected disabled occurrence {name:?} to remain visible and unsuppressed"
    );
    assert!(
        occ.disabled,
        "expected occurrence {name:?} to be disabled (dimmed)"
    );
    let capture = capture_viewport(world);
    let bounds = observe_orientation_solid(&capture)
        .expect("expected disabled occurrence geometry to remain visible in viewport");
    NORMAL_CAPTURE.with(|cell| {
        if let Some(normal) = cell.borrow().as_ref() {
            let single_occurrence = world
                .state()
                .browser
                .map(|browser| browser.occurrences.len() == 1)
                .unwrap_or(false);
            if single_occurrence {
                assert!(
                    solid_pixels_differ(normal, &capture, bounds),
                    "expected dimmed viewport shading to differ from normal shaded appearance"
                );
            }
        }
    });
}

fn assert_occurrence_normal(world: &mut ApplicationWorld, name: &str) {
    let occ = find_occurrence(world, name);
    assert!(
        !occ.hidden && !occ.suppressed,
        "expected occurrence {name:?} to remain visible and unsuppressed"
    );
    assert!(
        !occ.disabled,
        "expected occurrence {name:?} to be enabled with normal shading"
    );
    let capture = capture_viewport(world);
    assert!(
        observe_orientation_solid(&capture).is_some(),
        "expected normal shaded occurrence geometry to be visible in viewport"
    );
}

#[given(
    "a disposable working copy of \"fixtures/cad/single-occurrence.oad\" with one enabled visible occurrence is active in the MCAD Software"
)]
fn disposable_single_occurrence_enabled_active(world: &mut ApplicationWorld) {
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
        "expected LayoutComponent:1 to start enabled and visible"
    );
    set_target_occurrence("LayoutComponent:1");
    store_normal_capture(world);
}

#[given(
    "the saved assembly fixture \"fixtures/cad/suppression-two-occurrences.oad\" is active with two visible overlapping occurrences in the MCAD Software"
)]
fn saved_two_overlapping_occurrences_active(world: &mut ApplicationWorld) {
    let path = fixture_path(SUPPRESSION_TWO_SRC);
    world.open_fixture(&path);
    settle(world);
    assert_tab_active(world, "suppression-two-occurrences.oad");
    assert_active_occurrence_count(world, 2);
    for name in ["LayoutComponent:1", "LayoutComponent:2"] {
        let occ = find_occurrence(world, name);
        assert!(
            !occ.hidden && !occ.disabled && !occ.suppressed,
            "expected {name:?} to start enabled and visible"
        );
    }
    set_target_occurrence("LayoutComponent:1");
    store_normal_capture(world);
}

#[given(regex = r"^([^\s]+) is visible in the assembly and listed in the browser$")]
fn occurrence_visible_and_listed(world: &mut ApplicationWorld, name: String) {
    let occ = find_occurrence(world, &name);
    assert!(
        !occ.hidden && !occ.suppressed && !occ.disabled,
        "expected {name:?} to be visible and enabled"
    );
    let _ = occurrence_row_run(world, &name);
    set_target_occurrence(&name);
    store_normal_capture(world);
}

#[given(regex = r"^([^\s]+) is listed in the assembly browser$")]
fn occurrence_listed_in_assembly_browser(world: &mut ApplicationWorld, name: String) {
    let _ = find_occurrence(world, &name);
    let _ = occurrence_row_run(world, &name);
    set_target_occurrence(&name);
}

#[given(regex = r"^([^\s]+) and ([^\s]+) are listed in the assembly browser$")]
fn two_occurrences_listed_in_assembly_browser(
    world: &mut ApplicationWorld,
    first: String,
    second: String,
) {
    for name in [&first, &second] {
        let _ = find_occurrence(world, name);
        let _ = occurrence_row_run(world, name);
    }
    set_target_occurrence(&first);
}

#[when(regex = r"^the user opens the secondary-button menu for the ([^\s]+) browser entry$")]
fn open_secondary_menu_for_browser_entry(world: &mut ApplicationWorld, name: String) {
    set_target_occurrence(&name);
    open_target_context_menu(world);
}

#[when(regex = r"^the user opens the occurrence context menu for ([^\s]+) again$")]
fn reopen_occurrence_context_menu_for_named(world: &mut ApplicationWorld, name: String) {
    set_target_occurrence(&name);
    open_target_context_menu(world);
}

#[then("Enabled is checked in the context menu")]
fn enabled_is_checked_in_context_menu(world: &mut ApplicationWorld) {
    assert_command_checked(world, "Enabled", true);
}

#[then("Enabled has no checkmark")]
fn enabled_has_no_checkmark(world: &mut ApplicationWorld) {
    assert_command_checked(world, "Enabled", false);
}

#[then(regex = r"^([^\s]+) remains listed in the browser$")]
fn occurrence_remains_listed_in_browser(world: &mut ApplicationWorld, name: String) {
    assert!(
        !diagnostics::command_popup_open(),
        "expected context menu to be closed"
    );
    let _ = find_occurrence(world, &name);
    let _ = occurrence_row_run(world, &name);
}

#[then("the component geometry remains visible with a dimmed appearance")]
#[then("its geometry remains visible with a dimmed appearance")]
fn geometry_remains_visible_dimmed(world: &mut ApplicationWorld) {
    assert_occurrence_dimmed(world, "LayoutComponent:1");
}

#[then("the component geometry returns to its normal shaded appearance")]
#[then("its geometry returns to its normal shaded appearance")]
fn geometry_returns_to_normal_shaded(world: &mut ApplicationWorld) {
    assert_occurrence_normal(world, "LayoutComponent:1");
}

#[then(regex = r"^([^\s]+) remains listed and visible with dimmed translucent shading$")]
fn occurrence_listed_and_dimmed_translucent(world: &mut ApplicationWorld, name: String) {
    assert!(
        !diagnostics::command_popup_open(),
        "expected context menu to be closed"
    );
    let _ = occurrence_row_run(world, &name);
    assert_occurrence_dimmed(world, &name);
}

#[then(regex = r"^([^\s]+) remains visible with normal shading$")]
#[then(regex = r"^([^\s]+) returns to normal shading$")]
fn occurrence_visible_with_normal_shading(world: &mut ApplicationWorld, name: String) {
    assert_occurrence_normal(world, &name);
}

#[when("the user reopens the same assembly file")]
fn user_reopens_same_assembly_file(world: &mut ApplicationWorld) {
    let path = world
        .saved_path
        .clone()
        .expect("expected saved assembly path before reopen");
    world.reopen_through_dialog(&path);
    settle(world);
    assert_tab_active(world, "single-occurrence.oad");
}
