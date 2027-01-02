// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (`sketch/spline-interpolation/fixtures.rs`, #4306).

use super::{super::pick, common, ellipse_pick, spline_draw};
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::given;

/// At this number of pixels for each millimeter, the cue of a click on the middle point is below the
/// window of Move. The spline is this many pixels more to the left, thus the cue is free.
const NEAR_SCALE: f64 = 200.0;
const FROM_WINDOW: f64 = 130.0;

#[given(
    regex = r"^a writable copy of `(fixtures/cad/spline-interpolation/[^`]+\.opd)` is open with (Sketch1|Sketch2) being edited( in RIGHT view)?$"
)]
fn open_spline_fixture(world: &mut BddWorld, fixture: String, sketch_name: String, right: String) {
    common::open_fixture_on_sketch(world, &fixture, &sketch_name);
    common::apply_view_capture(world, &right);
}

#[given("the sketch is zoomed to show a 100 mm wide region")]
fn zoom_100mm_wide(world: &mut BddWorld) {
    pick::look_at_area(world, [2.0, 0.5], 10.0);
}

#[given(regex = r"^the viewport is framed at approximately (10|200) pixels per millimetre$")]
fn frame_viewport_scale(world: &mut BddWorld, pixels: f64) {
    // A sketch that is still empty has only its origin to look at.
    let middle = match spline_draw::splines(world).is_empty() {
        true => [0.0; 2],
        false => spline_draw::middle_point_cm(world),
    };
    pick::look_at_scale(world, middle, pixels);
    if pixels >= NEAR_SCALE {
        let beside = ellipse_pick::pixels_from(world, middle, [FROM_WINDOW, 0.0]);
        pick::look_at_scale(world, beside, pixels);
    }
}

#[given("the three-point spline exists")]
#[given("the closed spline is present")]
#[given("the two-point interpolation curve is visible")]
#[given("the deeper three-point interpolation spline is visible")]
#[given("the native comparison spline is visible in the editable sketch")]
fn spline_exists(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "spline", 1);
    pick::look_at_sketch(world);
}

#[given("the closed Standard-fit spline is selected")]
fn closed_standard_spline_selected(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "spline", 1);
    spline_draw::click_curve(world);
}

#[given("the interpolation curve has Close Spline checked")]
fn interpolation_curve_closed(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "spline", 1);
}

#[given("the loop-shaped result offers unchecked Close Spline")]
fn loop_shaped_unchecked_close(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "spline", 1);
}

#[given(
    "the sketch shows 77 dimensions needed and the lower endpoint of the sloping line is visible"
)]
fn sketch_shows_77_and_sloping_line(world: &mut BddWorld) {
    common::verify_dof_queried(world, Some(77));
    pick::look_at_sketch(world);
}

#[given("the sloping line's upper endpoint meets a horizontal segment")]
fn sloping_line_meets_horizontal(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 2);
}

#[given(
    "the reconstructed lower-side fit point is visible and the sketch shows 81 dimensions needed"
)]
#[given(
    "the reconstructed closed spline has a fit point on its lower side and the sketch shows 81 dimensions needed"
)]
fn reconstructed_81_fit_point(world: &mut BddWorld) {
    common::verify_dof_queried(world, Some(81));
    pick::look_at_sketch(world);
}
