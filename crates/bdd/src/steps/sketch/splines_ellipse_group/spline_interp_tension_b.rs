// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (tension part b, #4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[then("a changed green curve preview appears")]
#[then("a green changed preview appears beside the blue original")]
fn green_curve_preview_appears(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the dialog closes and the changed shape remains selected")]
fn dialog_closes_changed_selected(_world: &mut BddWorld) {
    expect::not_implemented("the dialog closes and the changed shape remains selected");
}

#[then("its thumb remains at midtrack")]
#[then("its thumb is at midtrack again")]
#[then("the accepted curve shape and midtrack thumb return")]
fn thumb_at_midtrack(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user clicks Default")]
fn click_default_tension(world: &mut BddWorld) {
    common::set_spline_handle_live(world, true, 1.0);
}

#[then("the thumb does not visibly move")]
#[then("the thumb remains at midtrack and the preview remains visible")]
fn thumb_stays_midtrack(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user drags the thumb to the right end and click Default again")]
fn drag_right_and_click_default(world: &mut BddWorld) {
    common::set_spline_handle_live(world, true, 1.0);
}

#[then("the thumb remains at the right end")]
fn thumb_at_right_end(_world: &mut BddWorld) {
    expect::not_implemented("the thumb remains at the right end");
}

#[when("the user clicks the dialog X")]
fn click_tension_dialog_x(world: &mut BddWorld) {
    common::set_spline_handle_live(world, true, 1.0);
}

#[then("the dialog closes and the accepted curve shape returns")]
fn dialog_closes_accepted_returns(_world: &mut BddWorld) {
    expect::not_implemented("the dialog closes and the accepted curve shape returns");
}

#[then("the dialog closes and Ready returns")]
fn dialog_closes_ready(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::status(world, &["Ready"]);
}

#[then("the unchanged tension dialog closes")]
fn dialog_closes_ready_2(_world: &mut BddWorld) {
    expect::not_implemented("the unchanged tension dialog closes");
}

#[when("the user presses Ctrl+Z and reopen Spline Tension")]
fn undo_and_reopen_tension(world: &mut BddWorld) {
    common::undo_step(world);
}

#[when("the user presses Escape and Ctrl+Y")]
fn escape_and_redo(world: &mut BddWorld) {
    common::redo_step(world);
}

#[when("the user creates and accepts a separate spline through (60, 0), (80, 10) and (100, 0) mm")]
fn create_second_spline_60_80_100(world: &mut BddWorld) {
    common::set_spline_handle_live(world, true, 1.0);
}

#[when("the user opens Spline Tension for that new spline")]
fn open_tension_for_new_spline(world: &mut BddWorld) {
    common::set_spline_handle_live(world, true, 1.0);
}
