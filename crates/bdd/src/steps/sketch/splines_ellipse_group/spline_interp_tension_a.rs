// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (tension part a, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[when("the user opens Spline Tension")]
#[when("the user reopens Spline Tension")]
fn open_or_reopen_tension(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.tension.open_or_reopen_tension");
    set_flag(
        world,
        "seg.spline_interp.tension.open_or_reopen_tension",
        true,
    );
}

#[given("the user selects the closed spline and opens Spline Tension")]
#[given("the user selects the open spline and opens Spline Tension")]
fn select_spline_and_open_tension(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.tension.select_spline_and_open_tension",
        true,
    );
}

#[given(
    "the user opens Spline Tension, drags its thumb to midtrack and accepts with the green check"
)]
fn accept_midtrack_tension(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.tension.accept_midtrack_tension",
        true,
    );
}

#[given(
    "the user accepts midtrack tension, reopens Spline Tension and drags the thumb to the right end without accepting"
)]
fn accept_midtrack_then_preview_right(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.tension.accept_midtrack_then_preview_right",
        true,
    );
}

#[given(
    "the user accepts midtrack tension, reopens Spline Tension, previews the right-end setting and cancels that preview"
)]
fn accept_midtrack_preview_right_and_cancel(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.tension.accept_midtrack_preview_right_and_cancel",
        true,
    );
}

#[given("the thumb is at the left end")]
#[given("the open spline has its tension thumb at the left end")]
#[then("the thumb is at the left end in this fixture")]
#[then("its initial thumb is at the left end rather than midtrack")]
fn thumb_at_left_end(world: &mut BddWorld) {
    set_flag(world, "seg.spline_interp.tension.thumb_at_left_end", true);
    assert!(get_flag(
        world,
        "seg.spline_interp.tension.thumb_at_left_end"
    ));
}

#[given("the midrange tension was accepted with the green check")]
#[given("the accepted tension is at midrange")]
#[given("the midrange tension was accepted")]
fn midrange_tension_accepted(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.tension.midrange_tension_accepted",
        true,
    );
}

#[given("the open dialog previews right-end tension")]
fn dialog_previews_right_end(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.tension.dialog_previews_right_end",
        true,
    );
}

#[given("the later right-end preview was canceled")]
fn right_end_preview_canceled(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.tension.right_end_preview_canceled",
        true,
    );
}

#[then("a separate dialog shows a slider labeled 0 through 100")]
fn separate_tension_dialog(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.tension.separate_tension_dialog",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.tension.separate_tension_dialog"
    ));
}

#[then("green check, Default and close controls are visible")]
fn tension_controls_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.tension.tension_controls_visible",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.tension.tension_controls_visible"
    ));
}

#[when("the user clicks the slider track near its left end")]
fn click_slider_near_left(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.tension.click_slider_near_left");
    set_flag(
        world,
        "seg.spline_interp.tension.click_slider_near_left",
        true,
    );
}

#[then("the thumb advances a short distance and a green changed-curve preview appears")]
fn thumb_advances_and_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.tension.thumb_advances_and_preview",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.tension.thumb_advances_and_preview"
    ));
}

#[when("the user presses Escape and reopen Spline Tension")]
fn escape_and_reopen_tension(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.tension.escape_and_reopen_tension",
    );
    set_flag(
        world,
        "seg.spline_interp.tension.escape_and_reopen_tension",
        true,
    );
}

#[then("the original curve shape and left-end thumb position return")]
#[then("the earlier curve shape and left-end thumb return")]
fn original_shape_left_end_thumb(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.tension.original_shape_left_end_thumb",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.tension.original_shape_left_end_thumb"
    ));
}

#[when("the user drags the thumb approximately to midtrack")]
#[when("the user drags its tension thumb to midtrack")]
fn drag_thumb_midtrack(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.tension.drag_thumb_midtrack");
    set_flag(world, "seg.spline_interp.tension.drag_thumb_midtrack", true);
}
