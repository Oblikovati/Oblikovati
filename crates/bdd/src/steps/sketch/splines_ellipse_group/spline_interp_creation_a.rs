// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (creation part a, #4306).

use crate::{
    steps::sketch::helpers::{record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, when};
#[given("Spline Interpolation is active")]
#[given("the user starts Spline Interpolation")]
#[when("the user starts Spline Interpolation")]
#[when("the user invokes Spline Interpolation")]
fn activate_spline_interpolation(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.creation.activate_spline_interpolation",
    );
    set_flag(
        world,
        "seg.spline_interp.creation.activate_spline_interpolation",
        true,
    );
}

#[given("the user starts Spline Interpolation and clicks the first fit point at (0, 0) mm")]
fn start_and_click_first(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.creation.start_and_click_first",
        true,
    );
}

#[given("the user starts Spline Interpolation and clicks fit points (0, 0) and (20, 10) mm")]
fn start_and_click_two(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.creation.start_and_click_two",
        true,
    );
}

#[given("the user starts Spline Interpolation and clicks fit points (20, 0) and (30, 20) mm")]
fn start_and_click_two_offset(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.creation.start_and_click_two_offset",
        true,
    );
}

#[given(
    "the user starts Spline Interpolation and clicks fit points (0, 0), (20, 10) and (40, 0) mm"
)]
fn start_and_click_three(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.creation.start_and_click_three",
        true,
    );
}

#[given(
    "the user starts Spline Interpolation, clicks fit points (0, 0), (20, 10) and (40, 0) mm, presses Enter and then Escape"
)]
fn create_three_point_and_exit(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.creation.create_three_point_and_exit",
        true,
    );
}

#[given(
    "the user starts Spline Interpolation, clicks fit points (0, 0) and (20, 10) mm, presses Enter and then Escape"
)]
fn create_two_point_and_exit(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.creation.create_two_point_and_exit",
        true,
    );
}

#[given(
    "the user starts Spline Interpolation, clicks (0, 0) mm, presses Enter and cancels the minimum-point diagnostic"
)]
fn start_one_point_fail_and_cancel(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.creation.start_one_point_fail_and_cancel",
        true,
    );
}

#[given("a two-point spline preview is displayed")]
fn two_point_preview_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.creation.two_point_preview_displayed",
        true,
    );
}

#[given("Enter committed the three-point spline and Escape exited creation")]
fn enter_committed_and_escape_exited(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.creation.enter_committed_and_escape_exited",
        true,
    );
}

#[given("three fit points have been supplied")]
fn three_fit_points_supplied(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.creation.three_fit_points_supplied",
        true,
    );
}

#[given("the minimum-point failure has reset spline creation to its first point")]
fn failure_reset_to_first_point(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.creation.failure_reset_to_first_point",
        true,
    );
}

#[when("the user clicks fit points (0, 0), (20, 10) and (40, 0) mm")]
#[when(
    "the user chooses Spline Interpolation and places fit points (0, 0), (20, 10) and (40, 0) mm"
)]
fn click_three_fit_points(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.creation.click_three_fit_points",
    );
    set_flag(
        world,
        "seg.spline_interp.creation.click_three_fit_points",
        true,
    );
}

#[when("the user selects fit points (0, 0) and (20, 10) mm separately")]
fn click_two_fit_points(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.creation.click_two_fit_points");
    set_flag(
        world,
        "seg.spline_interp.creation.click_two_fit_points",
        true,
    );
}

#[when("the user selects fit points (0, 0), (20, 20), and (-20, 20) mm")]
fn click_loop_three_points(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.creation.click_loop_three_points",
    );
    set_flag(
        world,
        "seg.spline_interp.creation.click_loop_three_points",
        true,
    );
}

#[when("inspects and dismisses the active context menu")]
fn inspect_and_dismiss_active_context(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.creation.inspect_and_dismiss_active_context",
    );
    set_flag(
        world,
        "seg.spline_interp.creation.inspect_and_dismiss_active_context",
        true,
    );
}

#[when("clicks the initial fit-point location at (0, 0) mm")]
fn click_initial_fit_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.creation.click_initial_fit_point",
    );
    set_flag(
        world,
        "seg.spline_interp.creation.click_initial_fit_point",
        true,
    );
}

#[when("the user clicks the green check")]
fn click_green_check(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.creation.click_green_check");
    set_flag(world, "seg.spline_interp.creation.click_green_check", true);
}

#[when("the user double-clicks the fit-point location (40, 0) mm")]
fn double_click_40_0(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.creation.double_click_40_0");
    set_flag(world, "seg.spline_interp.creation.double_click_40_0", true);
}

#[when("the user presses Enter and Escape separately")]
#[when("the user presses Return then Escape")]
fn enter_then_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.creation.enter_then_escape");
    set_flag(world, "seg.spline_interp.creation.enter_then_escape", true);
}
