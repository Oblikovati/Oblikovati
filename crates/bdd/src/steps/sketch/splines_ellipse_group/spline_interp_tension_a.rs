// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (tension part a, #4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user opens Spline Tension")]
#[when("the user reopens Spline Tension")]
fn open_or_reopen_tension(world: &mut BddWorld) {
    common::set_spline_handle_live(world, true, 1.0);
}

#[given("the user selects the closed spline and opens Spline Tension")]
#[given("the user selects the open spline and opens Spline Tension")]
fn select_spline_and_open_tension(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given(
    "the user opens Spline Tension, drags its thumb to midtrack and accepts with the green check"
)]
fn accept_midtrack_tension(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given(
    "the user accepts midtrack tension, reopens Spline Tension and drags the thumb to the right end without accepting"
)]
fn accept_midtrack_then_preview_right(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given(
    "the user accepts midtrack tension, reopens Spline Tension, previews the right-end setting and cancels that preview"
)]
fn accept_midtrack_preview_right_and_cancel(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the thumb is at the left end")]
#[given("the open spline has its tension thumb at the left end")]
fn thumb_at_left_end(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("the thumb is at the left end in this fixture")]
#[then("its initial thumb is at the left end rather than midtrack")]
fn thumb_at_left_end_2(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the midrange tension was accepted with the green check")]
#[given("the accepted tension is at midrange")]
#[given("the midrange tension was accepted")]
fn midrange_tension_accepted(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the open dialog previews right-end tension")]
fn dialog_previews_right_end(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the later right-end preview was canceled")]
fn right_end_preview_canceled(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[then("a separate dialog shows a slider labeled 0 through 100")]
fn separate_tension_dialog(_world: &mut BddWorld) {
    expect::not_implemented("a separate dialog shows a slider labeled 0 through 100");
}

#[then("green check, Default and close controls are visible")]
fn tension_controls_visible(_world: &mut BddWorld) {
    expect::not_implemented("green check, Default and close controls are visible");
}

#[when("the user clicks the slider track near its left end")]
fn click_slider_near_left(world: &mut BddWorld) {
    common::set_spline_handle_live(world, true, 1.0);
}

#[then("the thumb advances a short distance and a green changed-curve preview appears")]
fn thumb_advances_and_preview(_world: &mut BddWorld) {
    expect::not_implemented(
        "the thumb advances a short distance and a green changed-curve preview appears",
    );
}

#[when("the user presses Escape and reopen Spline Tension")]
fn escape_and_reopen_tension(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the original curve shape and left-end thumb position return")]
#[then("the earlier curve shape and left-end thumb return")]
fn original_shape_left_end_thumb(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user drags the thumb approximately to midtrack")]
#[when("the user drags its tension thumb to midtrack")]
fn drag_thumb_midtrack(world: &mut BddWorld) {
    common::set_spline_handle_live(world, true, 1.0);
}
