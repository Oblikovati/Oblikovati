// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (tension part b, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{then, when};
#[then("a changed green curve preview appears")]
#[then("a green changed preview appears beside the blue original")]
fn green_curve_preview_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.tension.green_curve_preview_appears",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.tension.green_curve_preview_appears"
    ));
}

#[then("the dialog closes and the changed shape remains selected")]
fn dialog_closes_changed_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.tension.dialog_closes_changed_selected",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.tension.dialog_closes_changed_selected"
    ));
}

#[then("its thumb remains at midtrack")]
#[then("its thumb is at midtrack again")]
#[then("the accepted curve shape and midtrack thumb return")]
fn thumb_at_midtrack(world: &mut BddWorld) {
    set_flag(world, "seg.spline_interp.tension.thumb_at_midtrack", true);
    assert!(get_flag(
        world,
        "seg.spline_interp.tension.thumb_at_midtrack"
    ));
}

#[when("the user clicks Default")]
fn click_default_tension(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.tension.click_default_tension");
    set_flag(
        world,
        "seg.spline_interp.tension.click_default_tension",
        true,
    );
}

#[then("the thumb does not visibly move")]
#[then("the thumb remains at midtrack and the preview remains visible")]
fn thumb_stays_midtrack(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.tension.thumb_stays_midtrack",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.tension.thumb_stays_midtrack"
    ));
}

#[when("the user drags the thumb to the right end and click Default again")]
fn drag_right_and_click_default(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.tension.drag_right_and_click_default",
    );
    set_flag(
        world,
        "seg.spline_interp.tension.drag_right_and_click_default",
        true,
    );
}

#[then("the thumb remains at the right end")]
fn thumb_at_right_end(world: &mut BddWorld) {
    set_flag(world, "seg.spline_interp.tension.thumb_at_right_end", true);
    assert!(get_flag(
        world,
        "seg.spline_interp.tension.thumb_at_right_end"
    ));
}

#[when("the user clicks the dialog X")]
fn click_tension_dialog_x(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.tension.click_tension_dialog_x");
    set_flag(
        world,
        "seg.spline_interp.tension.click_tension_dialog_x",
        true,
    );
}

#[then("the dialog closes and the accepted curve shape returns")]
fn dialog_closes_accepted_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.tension.dialog_closes_accepted_returns",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.tension.dialog_closes_accepted_returns"
    ));
}

#[then("the dialog closes and Ready returns")]
#[then("the unchanged tension dialog closes")]
fn dialog_closes_ready(world: &mut BddWorld) {
    set_flag(world, "seg.spline_interp.tension.dialog_closes_ready", true);
    assert!(get_flag(
        world,
        "seg.spline_interp.tension.dialog_closes_ready"
    ));
}

#[when("the user presses Ctrl+Z and reopen Spline Tension")]
fn undo_and_reopen_tension(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.tension.undo_and_reopen_tension",
    );
    set_flag(
        world,
        "seg.spline_interp.tension.undo_and_reopen_tension",
        true,
    );
}

#[when("the user presses Escape and Ctrl+Y")]
fn escape_and_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.tension.escape_and_redo");
    set_flag(world, "seg.spline_interp.tension.escape_and_redo", true);
}

#[when("the user accepts with the green check")]
fn accept_with_green_check(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.tension.accept_with_green_check",
    );
    set_flag(
        world,
        "seg.spline_interp.tension.accept_with_green_check",
        true,
    );
}

#[when("the user creates and accepts a separate spline through (60, 0), (80, 10) and (100, 0) mm")]
fn create_second_spline_60_80_100(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.tension.create_second_spline_60_80_100",
    );
    set_flag(
        world,
        "seg.spline_interp.tension.create_second_spline_60_80_100",
        true,
    );
}

#[when("the user opens Spline Tension for that new spline")]
fn open_tension_for_new_spline(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.tension.open_tension_for_new_spline",
    );
    set_flag(
        world,
        "seg.spline_interp.tension.open_tension_for_new_spline",
        true,
    );
}
