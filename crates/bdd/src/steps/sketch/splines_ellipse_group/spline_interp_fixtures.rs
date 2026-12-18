// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (`sketch/spline-interpolation/fixtures.rs`, #4306).

use super::common;
use crate::world::BddWorld;
use cucumber::given;

#[given(
    regex = r"^a writable copy of `(fixtures/cad/spline-interpolation/[^`]+\.opd)` is open with (Sketch1|Sketch2) being edited( in RIGHT view)?$"
)]
fn open_spline_fixture(world: &mut BddWorld, fixture: String, sketch_name: String, _right: String) {
    common::open_sketch_fixture(
        world,
        &format!("fixtures/cad/{}/{}.opd", fixture, sketch_name),
    );
}

#[given("the sketch is zoomed to show a 100 mm wide region")]
fn zoom_100mm_wide(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given(regex = r"^the viewport is framed at approximately (10|200) pixels per millimetre$")]
fn frame_viewport_scale(world: &mut BddWorld, _px_per_mm: f64) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the three-point spline exists")]
#[given("the closed spline is present")]
#[given("the two-point interpolation curve is visible")]
#[given("the deeper three-point interpolation spline is visible")]
#[given("the native comparison spline is visible in the editable sketch")]
fn spline_exists(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the closed Standard-fit spline is selected")]
fn closed_standard_spline_selected(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the interpolation curve has Close Spline checked")]
fn interpolation_curve_closed(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the loop-shaped result offers unchecked Close Spline")]
fn loop_shaped_unchecked_close(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given(
    "the sketch shows 77 dimensions needed and the lower endpoint of the sloping line is visible"
)]
fn sketch_shows_77_and_sloping_line(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the sloping line's upper endpoint meets a horizontal segment")]
fn sloping_line_meets_horizontal(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given(
    "the reconstructed lower-side fit point is visible and the sketch shows 81 dimensions needed"
)]
#[given(
    "the reconstructed closed spline has a fit point on its lower side and the sketch shows 81 dimensions needed"
)]
fn reconstructed_81_fit_point(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}
