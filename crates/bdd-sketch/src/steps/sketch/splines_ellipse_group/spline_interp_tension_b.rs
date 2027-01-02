// SPDX-License-Identifier: GPL-2.0-only
//! Accept, Default, Close and history of Spline Tension (#4306, #4430).

use super::{common, spline_draw, spline_tension};
use crate::{steps::expect, world::BddWorld};
use cucumber::{then, when};

const MIDDLE: f64 = 50.0;
const RIGHT: f64 = 100.0;
/// The second spline of the scenario, in millimeters.
const SECOND: [[f64; 2]; 3] = [[60.0, 0.0], [80.0, 10.0], [100.0, 0.0]];

#[then("a changed green curve preview appears")]
#[then("a green changed preview appears beside the blue original")]
fn green_curve_preview_appears(world: &mut BddWorld) {
    spline_tension::thumb_is_at(world, MIDDLE);
    spline_tension::preview_is_drawn(world, true);
}

#[then("the dialog closes and the changed shape remains selected")]
fn dialog_closes_changed_selected(world: &mut BddWorld) {
    spline_tension::closed(world);
    expect::selected(world, 1);
}

#[then("its thumb remains at midtrack")]
#[then("its thumb is at midtrack again")]
#[then("the accepted curve shape and midtrack thumb return")]
#[then("the thumb does not visibly move")]
fn thumb_at_midtrack(world: &mut BddWorld) {
    spline_tension::thumb_is_at(world, MIDDLE);
}

#[then("the thumb remains at midtrack and the preview remains visible")]
fn midtrack_preview_remains(world: &mut BddWorld) {
    green_curve_preview_appears(world);
}

#[when("the user clicks Default")]
fn click_default_tension(world: &mut BddWorld) {
    common::click_ui(world, "Default");
}

#[when("the user drags the thumb to the right end and click Default again")]
fn drag_right_and_click_default(world: &mut BddWorld) {
    spline_tension::drag_to(world, RIGHT);
    common::click_ui(world, "Default");
}

#[then("the thumb remains at the right end")]
fn thumb_at_right_end(world: &mut BddWorld) {
    spline_tension::thumb_is_at(world, RIGHT);
}

#[when("the user clicks the dialog X")]
fn click_tension_dialog_x(world: &mut BddWorld) {
    common::click_ui(world, "Close");
}

#[then("the dialog closes and the accepted curve shape returns")]
#[then("the unchanged tension dialog closes")]
fn tension_dialog_closes(world: &mut BddWorld) {
    spline_tension::closed(world);
}

#[then("the dialog closes and Ready returns")]
fn dialog_closes_ready(world: &mut BddWorld) {
    spline_tension::closed(world);
    expect::status(world, &["Ready"]);
}

#[when("the user presses Ctrl+Z and reopen Spline Tension")]
fn undo_and_reopen_tension(world: &mut BddWorld) {
    common::undo_step(world);
    spline_tension::open(world);
}

#[when("the user presses Escape and Ctrl+Y")]
fn escape_and_redo(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    spline_tension::closed(world);
    common::redo_step(world);
}

#[when("the user creates and accepts a separate spline through (60, 0), (80, 10) and (100, 0) mm")]
fn create_second_spline_60_80_100(world: &mut BddWorld) {
    spline_draw::start_interp_and_click(world, &SECOND);
    spline_draw::accept_ok(world);
    super::super::primitives_group::rect_tool::leave(world);
    spline_draw::count_is(world, 2);
}

#[when("the user opens Spline Tension for that new spline")]
fn open_tension_for_new_spline(world: &mut BddWorld) {
    spline_draw::choose_menu_of(world, 1, "Spline Tension");
    expect::panel_open(world, &["Spline Tension"], true);
}
