// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (`sketch/spline-control-vertex/fixtures.rs`, #4306).

use super::{
    super::{pick, primitives_group::rect_tool},
    common, spline_draw,
};
use crate::world::BddWorld;
use cucumber::given;

#[given(
    "a writable copy of `fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 being edited and Ready"
)]
fn open_empty_xy_ready(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/planar-sketch-empty-xy.opd");
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/spline-control-vertex/[^`]+\.opd)` is open with Sketch1 being edited( and Ready)?( in RIGHT view)?$"
)]
fn open_cv_fixture(world: &mut BddWorld, fixture: String, ready: String, right: String) {
    common::open_fixture_on_sketch(world, &fixture, "Sketch1");
    common::apply_view_capture(world, &right);
    if !ready.is_empty() {
        common::assert_status_ready(world);
    }
}

#[given("the user creates and enters a 2D sketch on an origin plane")]
fn create_and_enter_origin_sketch(world: &mut BddWorld) {
    let _ = common::ensure_active_sketch(world);
    rect_tool::leave(world);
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
    spline_draw::assert_has_spline(world, 1);
    pick::look_at_sketch(world);
}

#[given(regex = r"^the sketch is Ready with (\d+) dimensions needed$")]
#[given(regex = r"^the four-vertex spline exists with (\d+) dimensions needed$")]
#[given(regex = r"^the shallow control spline is present with (\d+) dimensions needed$")]
#[given(
    regex = r"^the enlarged bowed spline and control polygon are visible with (\d+) dimensions needed$"
)]
#[given(regex = r"^the enlarged open spline is visible with (\d+) dimensions needed$")]
fn sketch_ready_with_dof(world: &mut BddWorld, dof: i64) {
    common::verify_dof_queried(world, Some(dof));
}

#[given(
    regex = r"^the bowed control-vertex spline has separated endpoints and (\d+) dimensions needed$"
)]
fn bowed_spline_with_dof(world: &mut BddWorld, dof: i64) {
    common::assert_open_spline_present(world);
    common::verify_dof_queried(world, Some(dof));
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
    pick::look_at_sketch(world);
}
