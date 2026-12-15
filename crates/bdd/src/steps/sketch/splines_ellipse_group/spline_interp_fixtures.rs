// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (`sketch/spline-interpolation/fixtures.rs`, #4306).

use crate::{
    steps::sketch::helpers::{set_flag, set_kv},
    world::BddWorld,
};
use cucumber::given;
#[given(
    regex = r"^a writable copy of `(fixtures/cad/spline-interpolation/[^`]+\.opd)` is open with (Sketch1|Sketch2) being edited( in RIGHT view)?$"
)]
fn open_spline_fixture(world: &mut BddWorld, fixture: String, sketch_name: String, right: String) {
    set_kv(
        world,
        "seg.spline_interp.fixtures.open_spline_fixture.fixture",
        fixture,
    );
    set_kv(
        world,
        "seg.spline_interp.fixtures.open_spline_fixture.sketch_name",
        sketch_name,
    );
    set_kv(
        world,
        "seg.spline_interp.fixtures.open_spline_fixture.right",
        right,
    );
    set_flag(
        world,
        "seg.spline_interp.fixtures.open_spline_fixture",
        true,
    );
}

#[given("the sketch is zoomed to show a 100 mm wide region")]
fn zoom_100mm_wide(world: &mut BddWorld) {
    set_flag(world, "seg.spline_interp.fixtures.zoom_100mm_wide", true);
}

#[given(regex = r"^the viewport is framed at approximately (10|200) pixels per millimetre$")]
fn frame_viewport_scale(world: &mut BddWorld, px_per_mm: f64) {
    set_kv(
        world,
        "seg.spline_interp.fixtures.frame_viewport_scale.px_per_mm",
        format!("{px_per_mm}"),
    );
    set_flag(
        world,
        "seg.spline_interp.fixtures.frame_viewport_scale",
        true,
    );
}

#[given("the three-point spline exists")]
#[given("the closed spline is present")]
#[given("the two-point interpolation curve is visible")]
#[given("the deeper three-point interpolation spline is visible")]
#[given("the native comparison spline is visible in the editable sketch")]
fn spline_exists(world: &mut BddWorld) {
    set_flag(world, "seg.spline_interp.fixtures.spline_exists", true);
}

#[given("the closed Standard-fit spline is selected")]
fn closed_standard_spline_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.fixtures.closed_standard_spline_selected",
        true,
    );
}

#[given("the interpolation curve has Close Spline checked")]
fn interpolation_curve_closed(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.fixtures.interpolation_curve_closed",
        true,
    );
}

#[given("the loop-shaped result offers unchecked Close Spline")]
fn loop_shaped_unchecked_close(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.fixtures.loop_shaped_unchecked_close",
        true,
    );
}

#[given(
    "the sketch shows 77 dimensions needed and the lower endpoint of the sloping line is visible"
)]
fn sketch_shows_77_and_sloping_line(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.fixtures.sketch_shows_77_and_sloping_line",
        true,
    );
}

#[given("the sloping line's upper endpoint meets a horizontal segment")]
fn sloping_line_meets_horizontal(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.fixtures.sloping_line_meets_horizontal",
        true,
    );
}

#[given(
    "the reconstructed lower-side fit point is visible and the sketch shows 81 dimensions needed"
)]
#[given(
    "the reconstructed closed spline has a fit point on its lower side and the sketch shows 81 dimensions needed"
)]
fn reconstructed_81_fit_point(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.fixtures.reconstructed_81_fit_point",
        true,
    );
}
