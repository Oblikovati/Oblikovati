// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 08 and 09: dense/coarse/hidden grid display and cancel restoration.
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers::{apply_sketch_options, click_window_button, ensure_active_sketch_with_dof};
use cucumber::{given, then, when};

#[given("Application Options Sketch shows Grid lines off and Minor grid lines on")]
fn options_grid_off_minor_on(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_none() {
        world.start_empty_sketch();
    }
    apply_sketch_options(world, |options| {
        options.grid_visible = false;
        options.minor_grid_visible = true;
        options.snap_to_grid = false;
    });
    world.open_application_options();
    assert!(!world.checked("Grid lines"));
    assert!(world.checked("Minor grid lines"));
}

#[given("Snap to grid is unchecked")]
#[then("Snap to grid is unchecked")]
#[then("Snap to grid remains unchecked")]
#[then("the snap setting remains unchecked")]
fn snap_option_unchecked(world: &mut ApplicationWorld) {
    assert!(!world.checked("Snap to grid"));
    assert!(!world.state().sketch_options.unwrap().snap_to_grid);
}

#[when("Grid lines is checked and Apply clicked")]
fn check_grid_lines_and_apply(world: &mut ApplicationWorld) {
    world.click_text("Grid lines");
    click_window_button(world, "Application Options", "Apply");
    world.pump(Vec::new());
}

#[then("a dense rectangular grid is visible behind the dialog")]
fn dense_grid_visible(world: &mut ApplicationWorld) {
    let options = world.state().sketch_options.unwrap();
    assert!(options.grid_visible && options.minor_grid_visible);
    assert!(
        has_grid_line_pixels(world, true),
        "expected dense minor+major rectangular grid lines visible behind dialog"
    );
}

#[when("Minor grid lines is cleared and Apply clicked")]
fn clear_minor_grid_and_apply(world: &mut ApplicationWorld) {
    world.click_text("Minor grid lines");
    click_window_button(world, "Application Options", "Apply");
    world.pump(Vec::new());
}

#[then("fine lines disappear and a coarse rectangular grid remains")]
fn coarse_grid_visible(world: &mut ApplicationWorld) {
    let options = world.state().sketch_options.unwrap();
    assert!(options.grid_visible && !options.minor_grid_visible);
    assert!(
        has_grid_line_pixels(world, false),
        "expected coarse major-only rectangular grid lines visible"
    );
}

#[given("Grid lines on and Minor grid lines off have been applied")]
fn grid_on_minor_off_applied(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_none() {
        ensure_active_sketch_with_dof(
            world,
            oblikovati_model::feature::work_plane::WorkPlaneOrigin::XY,
            71,
        );
    }
    apply_sketch_options(world, |options| {
        options.grid_visible = true;
        options.minor_grid_visible = false;
        options.snap_to_grid = false;
    });
    world.open_application_options();
    assert!(world.checked("Grid lines"));
    assert!(!world.checked("Minor grid lines"));
}

#[when("Grid lines is cleared without Apply and Cancel clicked")]
fn clear_grid_lines_and_cancel(world: &mut ApplicationWorld) {
    world.click_text("Grid lines");
    click_window_button(world, "Application Options", "Cancel");
    assert!(diagnostics::window_geometry("Application Options").is_none());
}

#[then("the applied coarse grid remains visible")]
fn applied_coarse_grid_remains(world: &mut ApplicationWorld) {
    coarse_grid_visible(world);
}

#[when("Application Options is reopened")]
fn reopen_application_options(world: &mut ApplicationWorld) {
    world.open_application_options();
}

#[then("Grid lines is checked and Minor grid lines is unchecked")]
fn grid_checked_minor_unchecked(world: &mut ApplicationWorld) {
    assert!(world.checked("Grid lines"));
    assert!(!world.checked("Minor grid lines"));
}

#[when("Minor grid lines is checked and Grid lines cleared and Apply clicked")]
fn check_minor_clear_grid_and_apply(world: &mut ApplicationWorld) {
    world.click_text("Minor grid lines");
    world.click_text("Grid lines");
    click_window_button(world, "Application Options", "Apply");
    world.pump(Vec::new());
}

#[then("the grid disappears while axes and geometry remain visible")]
fn grid_disappears_axes_and_geometry_remain(world: &mut ApplicationWorld) {
    let options = world.state().sketch_options.unwrap();
    assert!(!options.grid_visible && options.minor_grid_visible && options.axes_visible);
    assert!(
        !world.edited_geometry().lines().is_empty()
            || !world.edited_geometry().circles().is_empty()
    );
}

#[then("the sketch returns with 71 dimensions needed and snapping off")]
fn returns_with_71_dof_snapping_off(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Application Options").is_none());
    assert_eq!(world.state().dimensions_needed, Some(71));
    assert!(!world.state().sketch_options.unwrap().snap_to_grid);
}

fn has_grid_line_pixels(world: &mut ApplicationWorld, expect_minor: bool) -> bool {
    let state = world.state();
    let options = state.sketch_options.expect("sketch options");
    if !options.grid_visible || options.minor_grid_visible != expect_minor {
        return false;
    }
    let capture = super::super::super::capture_framebuffer(&mut world.app().window.native);
    let width = capture.extent[0] as usize;
    let height = capture.extent[1] as usize;
    let sample_x = width.saturating_sub(120);
    let base_y = 180usize.min(height.saturating_sub(1));
    let end_y = height.saturating_sub(80);
    let mut peaks = 0usize;
    let mut baseline = [0u8; 3];
    for y in base_y..end_y {
        let at = (y * width + sample_x) * 4;
        let rgb = [capture.rgba[at], capture.rgba[at + 1], capture.rgba[at + 2]];
        if y == base_y {
            baseline = rgb;
            continue;
        }
        let diff: usize = (0..3).map(|c| rgb[c].abs_diff(baseline[c]) as usize).sum();
        if diff >= 12 {
            peaks += 1;
        }
    }
    peaks > 0
}
