// SPDX-License-Identifier: GPL-2.0-only
//! Fixture loading and camera framing steps for `features/sketch/spline-interpolation`.
use super::*;
use cucumber::given;
use oblikovati_automation::PartViewDisplayAccess;

fn copy_and_open_fixture(
    world: &mut ApplicationWorld,
    relative: &str,
    sketch_name: &str,
    right_view: bool,
) {
    let source = super::super::super::scenario_root().join(relative);
    let file_name = source
        .file_name()
        .expect("fixture file name")
        .to_string_lossy()
        .into_owned();
    let dest = world.scratch_folder().join(file_name);
    std::fs::copy(&source, &dest)
        .unwrap_or_else(|err| panic!("copy fixture {source:?} -> {dest:?}: {err}"));
    // If an earlier background step opened a sketch on another document, finish it first.
    if world.app().owner.active_sketch_edit().is_some() {
        let _ = world.app().owner.finish_sketch_edit();
    }
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&dest, true)
        .unwrap_or_else(|err| panic!("open fixture {dest:?}: {err}"));
    world.pump(Vec::new());
    let sketch_id = {
        let session = world
            .app()
            .owner
            .documents()
            .workspace()
            .session(document)
            .expect("opened fixture session");
        session
            .snapshot()
            .sketches
            .sketches()
            .iter()
            .find(|s| s.name() == sketch_name)
            .unwrap_or_else(|| panic!("expected {sketch_name} in {relative}"))
            .id()
    };
    world
        .app()
        .owner
        .begin_sketch_edit(document, sketch_id)
        .unwrap_or_else(|err| panic!("begin edit {sketch_name} in {relative}: {err}"));
    world.pump(Vec::new());
    world.pump(Vec::new());
    if right_view {
        orient_right_view(world);
    }
    world.expect_ready();
    world.remember_sketch_baseline();
}

fn orient_right_view(world: &mut ApplicationWorld) {
    use oblikovati_api::types::RIGHT_VIEW_ORIENTATION;
    let mut display = crate::part_view_display::WindowPartViewDisplay(&mut world.app().window);
    if let Ok(current) = display.camera()
        && let Ok(right) = display.orient(&current, RIGHT_VIEW_ORIENTATION)
    {
        let _ = display.apply(&right);
    }
    world.pump(Vec::new());
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/(?:spline-interpolation/[^`]+|planar-sketch-empty-xy)\.opd)` is open with (Sketch1|Sketch2) being edited( in RIGHT view)?$"
)]
fn open_spline_fixture(
    world: &mut ApplicationWorld,
    fixture: String,
    sketch_name: String,
    right: String,
) {
    copy_and_open_fixture(world, &fixture, &sketch_name, !right.is_empty());
}

#[given("the sketch is zoomed to show a 100 mm wide region")]
fn zoom_100mm_wide(world: &mut ApplicationWorld) {
    frame_pixels_per_mm(world, 10.0);
}

#[given(regex = r"^the viewport is framed at approximately (10|200) pixels per millimetre$")]
fn frame_viewport_scale(world: &mut ApplicationWorld, px_per_mm: f64) {
    frame_pixels_per_mm(world, px_per_mm);
}

pub(super) fn frame_pixels_per_mm(world: &mut ApplicationWorld, px_per_mm: f64) {
    let mut display = crate::part_view_display::WindowPartViewDisplay(&mut world.app().window);
    if let Ok(mut camera) = display.camera() {
        // Working units are centimetres (10 mm = 1 cm). Viewport width ~1440 px.
        // Visible width in cm = (1440 / px_per_mm) / 10.0.
        let width_cm = (1440.0 / px_per_mm) / 10.0;
        camera.scale = width_cm.max(0.05);
        let _ = display.apply(&camera);
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("the three-point spline exists")]
#[given("the closed spline is present")]
#[given("the two-point interpolation curve is visible")]
#[given("the deeper three-point interpolation spline is visible")]
#[given("the native comparison spline is visible in the editable sketch")]
fn spline_exists(world: &mut ApplicationWorld) {
    assert!(!world.edited_geometry().splines().is_empty());
}

#[given("the closed Standard-fit spline is selected")]
fn closed_standard_spline_selected(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let px = spline_curve_pixel(world, &spline);
    syn_click(world, px);
    world.pump(Vec::new());
}

#[given("the interpolation curve has Close Spline checked")]
fn interpolation_curve_closed(world: &mut ApplicationWorld) {
    assert!(first_spline(world).closed());
}

#[given("the loop-shaped result offers unchecked Close Spline")]
fn loop_shaped_unchecked_close(world: &mut ApplicationWorld) {
    assert!(!first_spline(world).closed());
}

#[given(
    "the sketch shows 77 dimensions needed and the lower endpoint of the sloping line is visible"
)]
fn sketch_shows_77_and_sloping_line(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(77);
    assert!(!world.edited_geometry().lines().is_empty());
}

#[given("the sloping line's upper endpoint meets a horizontal segment")]
fn sloping_line_meets_horizontal(world: &mut ApplicationWorld) {
    assert!(world.edited_geometry().lines().len() >= 2);
}

#[given("the sketch shows 142 dimensions needed")]
fn sketch_shows_142_dof(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(142);
}

#[given(
    "the reconstructed lower-side fit point is visible and the sketch shows 81 dimensions needed"
)]
#[given(
    "the reconstructed closed spline has a fit point on its lower side and the sketch shows 81 dimensions needed"
)]
fn reconstructed_81_fit_point(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(81);
    assert!(first_spline(world).points().len() >= 5);
}
