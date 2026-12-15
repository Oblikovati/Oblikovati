// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (`sketch/spline-control-vertex/fixtures.rs`, #4306).

use crate::{
    steps::sketch::helpers::{set_counter, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::given;
#[given(
    "a writable copy of `fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 being edited and Ready"
)]
fn open_empty_xy_ready(world: &mut BddWorld) {
    set_flag(world, "seg.spline_cv.fixtures.open_empty_xy_ready", true);
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/spline-control-vertex/[^`]+\.opd)` is open with Sketch1 being edited( and Ready)?( in RIGHT view)?$"
)]
fn open_cv_fixture(world: &mut BddWorld, fixture: String, _ready: String, right: String) {
    set_kv(
        world,
        "seg.spline_cv.fixtures.open_cv_fixture.fixture",
        fixture,
    );
    set_kv(world, "seg.spline_cv.fixtures.open_cv_fixture.right", right);
    set_flag(world, "seg.spline_cv.fixtures.open_cv_fixture", true);
}

#[given("the user creates and enters a 2D sketch on an origin plane")]
fn create_and_enter_origin_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.fixtures.create_and_enter_origin_sketch",
        true,
    );
}

#[given("the open control-vertex spline exists")]
#[given("the control-vertex spline and its control polygon are visible")]
#[given("the open curved control spline is present")]
#[given("the control spline and its polygon are visible")]
#[given("the shallow spline and separate return-to-start curve are visible")]
#[given("the shallow spline is visible")]
#[given("the return-to-start loop-shaped spline and its control polygon are visible")]
#[given("the accepted two-vertex control spline is present")]
#[given("the open control-vertex spline and separate rectangle are visible")]
fn cv_spline_visible(world: &mut BddWorld) {
    set_flag(world, "seg.spline_cv.fixtures.cv_spline_visible", true);
}

#[given(regex = r"^the sketch is Ready with (\d+) dimensions needed$")]
#[given(regex = r"^the four-vertex spline exists with (\d+) dimensions needed$")]
#[given(regex = r"^the shallow control spline is present with (\d+) dimensions needed$")]
#[given(
    regex = r"^the enlarged bowed spline and control polygon are visible with (\d+) dimensions needed$"
)]
#[given(regex = r"^the enlarged open spline is visible with (\d+) dimensions needed$")]
#[given(
    regex = r"^the bowed control-vertex spline has separated endpoints and (\d+) dimensions needed$"
)]
fn sketch_ready_with_dof(world: &mut BddWorld, dof: usize) {
    set_counter(
        world,
        "seg.spline_cv.fixtures.sketch_ready_with_dof.dof",
        dof,
    );
    set_flag(world, "seg.spline_cv.fixtures.sketch_ready_with_dof", true);
}

#[given("the window and viewport match the recorded 1700 by 1012 pixel layout")]
#[given(
    "the 1700 by 1012 pixel window is framed so the recorded insertion location lies over the shallow spline selection region"
)]
#[given(
    "the 1700 by 1012 pixel window is framed so the recorded insertion locations lie over the shallow spline selection region"
)]
#[given(
    "the apparent interior vertex appears at (1450, 920) in the recorded 1700 by 1012 pixel window layout"
)]
#[given(
    "the off-curve vertex appears at (309, 243) in the recorded 1700 by 1012 pixel window layout"
)]
#[given("the left endpoint appears at (758, 371) in the recorded 1700 by 1012 pixel window layout")]
fn frame_recorded_layout(world: &mut BddWorld) {
    set_flag(world, "seg.spline_cv.fixtures.frame_recorded_layout", true);
}
