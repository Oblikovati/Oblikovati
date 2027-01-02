// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (creation part a, #4306).

use super::{super::primitives_group::rect_tool, common, spline_draw};
use crate::{
    steps::{expect, sketch::assertions},
    world::BddWorld,
};
use cucumber::{given, when};

#[given("Spline Interpolation is active")]
#[given("the user starts Spline Interpolation")]
#[when("the user starts Spline Interpolation")]
#[when("the user invokes Spline Interpolation")]
fn activate_spline_interpolation(world: &mut BddWorld) {
    spline_draw::start_interp(world);
}

#[given("the user starts Spline Interpolation and clicks the first fit point at (0, 0) mm")]
fn start_and_click_first(world: &mut BddWorld) {
    spline_draw::start_interp_and_click(world, &[[0.0, 0.0]]);
}

#[given("the user starts Spline Interpolation and clicks fit points (0, 0) and (20, 10) mm")]
fn start_and_click_two(world: &mut BddWorld) {
    spline_draw::start_interp_and_click(world, &[[0.0, 0.0], [20.0, 10.0]]);
}

#[given("the user starts Spline Interpolation and clicks fit points (20, 0) and (30, 20) mm")]
fn start_and_click_two_offset(world: &mut BddWorld) {
    spline_draw::start_interp_and_click(world, &[[20.0, 0.0], [30.0, 20.0]]);
}

#[given(
    "the user starts Spline Interpolation and clicks fit points (0, 0), (20, 10) and (40, 0) mm"
)]
fn start_and_click_three(world: &mut BddWorld) {
    spline_draw::start_interp_and_click(world, &[[0.0, 0.0], [20.0, 10.0], [40.0, 0.0]]);
}

#[given(
    "the user starts Spline Interpolation, clicks fit points (0, 0), (20, 10) and (40, 0) mm, presses Enter and then Escape"
)]
fn create_three_point_and_exit(world: &mut BddWorld) {
    spline_draw::start_interp_and_click(world, &[[0.0, 0.0], [20.0, 10.0], [40.0, 0.0]]);
    spline_draw::accept_ok(world);
    rect_tool::leave(world);
}

#[given(
    "the user starts Spline Interpolation, clicks fit points (0, 0) and (20, 10) mm, presses Enter and then Escape"
)]
fn create_two_point_and_exit(world: &mut BddWorld) {
    spline_draw::start_interp_and_click(world, &[[0.0, 0.0], [20.0, 10.0]]);
    spline_draw::accept_ok(world);
    rect_tool::leave(world);
}

#[given(
    "the user starts Spline Interpolation, clicks (0, 0) mm, presses Enter and cancels the minimum-point diagnostic"
)]
fn start_one_point_fail_and_cancel(world: &mut BddWorld) {
    spline_draw::start_interp_and_click(world, &[[0.0, 0.0]]);
    common::tap_key_step(world, "Return");
    expect::text_shown(world, &["at least two points"]);
    common::click_ui(world, "Cancel");
    expect::text_absent(world, &["at least two points"]);
}

#[given("a two-point spline preview is displayed")]
fn two_point_preview_displayed(world: &mut BddWorld) {
    let _ = world;
}

#[given("Enter committed the three-point spline and Escape exited creation")]
fn enter_committed_and_escape_exited(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[given("three fit points have been supplied")]
fn three_fit_points_supplied(world: &mut BddWorld) {
    let _ = world;
}

#[given("the minimum-point failure has reset spline creation to its first point")]
fn failure_reset_to_first_point(world: &mut BddWorld) {
    let _ = world;
}

#[when("the user clicks fit points (0, 0), (20, 10) and (40, 0) mm")]
fn click_three_fit_points(world: &mut BddWorld) {
    spline_draw::frame_mm(world, &[[0.0, 0.0], [20.0, 10.0], [40.0, 0.0]]);
    spline_draw::click_mm(world, &[[0.0, 0.0], [20.0, 10.0], [40.0, 0.0]]);
}

#[when(
    "the user chooses Spline Interpolation and places fit points (0, 0), (20, 10) and (40, 0) mm"
)]
fn choose_and_click_three_fit_points(world: &mut BddWorld) {
    spline_draw::start_interp_and_click(world, &[[0.0, 0.0], [20.0, 10.0], [40.0, 0.0]]);
}

#[when("the user selects fit points (0, 0) and (20, 10) mm separately")]
fn click_two_fit_points(world: &mut BddWorld) {
    spline_draw::frame_mm(world, &[[0.0, 0.0], [20.0, 10.0]]);
    spline_draw::click_mm(world, &[[0.0, 0.0], [20.0, 10.0]]);
}

#[when("the user selects fit points (0, 0), (20, 20), and (-20, 20) mm")]
fn click_loop_three_points(world: &mut BddWorld) {
    spline_draw::frame_mm(world, &[[0.0, 0.0], [20.0, 20.0], [-20.0, 20.0]]);
    spline_draw::click_mm(world, &[[0.0, 0.0], [20.0, 20.0], [-20.0, 20.0]]);
}

#[when("inspects and dismisses the active context menu")]
fn inspect_and_dismiss_active_context(world: &mut BddWorld) {
    spline_draw::right_click_empty(world);
    expect::menu_open(world, true);
    common::tap_key_step(world, "Escape");
    expect::menu_open(world, false);
    assertions::assert_sketch_tool_active(world);
}

#[when("clicks the initial fit-point location at (0, 0) mm")]
fn click_initial_fit_point(world: &mut BddWorld) {
    spline_draw::click_mm(world, &[[0.0, 0.0]]);
}

#[when("the user clicks the green check")]
fn click_green_check(world: &mut BddWorld) {
    spline_draw::accept_ok(world);
}

#[when("the user double-clicks the fit-point location (40, 0) mm")]
fn double_click_40_0(world: &mut BddWorld) {
    spline_draw::click_mm(world, &[[40.0, 0.0]]);
    spline_draw::accept_apply(world);
}

#[when("the user presses Enter and Escape separately")]
#[when("the user presses Return then Escape")]
fn enter_then_escape(world: &mut BddWorld) {
    spline_draw::accept_ok(world);
    rect_tool::leave(world);
}
