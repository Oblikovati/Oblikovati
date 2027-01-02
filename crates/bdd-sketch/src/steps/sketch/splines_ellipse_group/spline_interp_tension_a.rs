// SPDX-License-Identifier: GPL-2.0-only
//! Opening and moving the slider of Spline Tension (#4306, #4430).

use super::{common, spline_history, spline_tension};
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, then, when};

/// The values at the ends and at the middle of the slider.
const LEFT: f64 = 0.0;
const MIDDLE: f64 = 50.0;
const RIGHT: f64 = 100.0;
/// A place on the track near its left end.
const NEAR_LEFT: f64 = 10.0;

#[given("the user selects the closed spline and opens Spline Tension")]
#[given("the user selects the open spline and opens Spline Tension")]
#[when("the user opens Spline Tension")]
#[when("the user reopens Spline Tension")]
fn open_or_reopen_tension(world: &mut BddWorld) {
    spline_history::note(world);
    spline_tension::open(world);
}

#[given(
    "the user opens Spline Tension, drags its thumb to midtrack and accepts with the green check"
)]
fn accept_midtrack_tension(world: &mut BddWorld) {
    open_or_reopen_tension(world);
    spline_tension::drag_to(world, MIDDLE);
    spline_tension::accept(world);
}

#[given(
    "the user accepts midtrack tension, reopens Spline Tension and drags the thumb to the right end without accepting"
)]
fn accept_midtrack_then_preview_right(world: &mut BddWorld) {
    accept_midtrack_tension(world);
    spline_tension::open(world);
    spline_tension::drag_to(world, RIGHT);
}

#[given(
    "the user accepts midtrack tension, reopens Spline Tension, previews the right-end setting and cancels that preview"
)]
fn accept_midtrack_preview_right_and_cancel(world: &mut BddWorld) {
    accept_midtrack_then_preview_right(world);
    common::tap_key_step(world, "Escape");
    spline_tension::closed(world);
}

#[given("the thumb is at the left end")]
#[given("the open spline has its tension thumb at the left end")]
#[then("the thumb is at the left end in this fixture")]
#[then("its initial thumb is at the left end rather than midtrack")]
fn thumb_at_left_end(world: &mut BddWorld) {
    spline_tension::thumb_is_at(world, LEFT);
}

#[given("the midrange tension was accepted with the green check")]
#[given("the midrange tension was accepted")]
#[given("the later right-end preview was canceled")]
fn no_tension_dialog(world: &mut BddWorld) {
    spline_tension::closed(world);
}

/// The dialog still previews the right end, thus only its history can show the accepted value.
#[given("the accepted tension is at midrange")]
#[given("the open dialog previews right-end tension")]
fn dialog_previews_right_end(world: &mut BddWorld) {
    spline_tension::thumb_is_at(world, RIGHT);
    spline_tension::preview_is_drawn(world, true);
}

#[then("a separate dialog shows a slider labeled 0 through 100")]
fn separate_tension_dialog(world: &mut BddWorld) {
    expect::text_shown(world, &["Spline Tension", "0", "100"]);
}

#[then("green check, Default and close controls are visible")]
fn tension_controls_visible(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK", "Default", "Close"], true);
}

#[when("the user clicks the slider track near its left end")]
fn click_slider_near_left(world: &mut BddWorld) {
    spline_tension::click_track(world, NEAR_LEFT);
}

#[then("the thumb advances a short distance and a green changed-curve preview appears")]
fn thumb_advances_and_preview(world: &mut BddWorld) {
    spline_tension::thumb_is_at(world, NEAR_LEFT);
    spline_tension::preview_is_drawn(world, true);
}

#[when("the user presses Escape and reopen Spline Tension")]
fn escape_and_reopen_tension(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    spline_tension::closed(world);
    spline_tension::open(world);
}

#[then("the original curve shape and left-end thumb position return")]
#[then("the earlier curve shape and left-end thumb return")]
fn original_shape_left_end_thumb(world: &mut BddWorld) {
    spline_tension::thumb_is_at(world, LEFT);
    spline_history::is_at(world, 0);
    spline_tension::preview_is_drawn(world, false);
}

#[when("the user drags the thumb approximately to midtrack")]
#[when("the user drags its tension thumb to midtrack")]
fn drag_thumb_midtrack(world: &mut BddWorld) {
    spline_tension::drag_to(world, MIDDLE);
}
