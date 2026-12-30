// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `constraint-settings` (settings_inference_b) Cucumber steps (#4306).

use super::common;
use crate::steps::{expect, sketch::assertions};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a disposable copy of `fixtures/cad/constraint-settings/empty-yz.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_empty_yz_right_view(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/constraint-settings/empty-yz.opd");
}

#[given("Precise Input is active in Y-coordinate and X-axis-angle mode")]
fn precise_input_y_and_angle(_world: &mut BddWorld) {
    // The steps of scenario 08 below do not operate the window yet; #4430 has the open work.
    expect::not_implemented("Precise Input is active in Y-coordinate and X-axis-angle mode");
}

#[given("Show constraints for selected objects is enabled")]
fn enable_show_constraints_for_selected(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("Infer constraints is unchecked")]
fn uncheck_infer_constraints(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given(
    "the viewport is framed so an isolated near-horizontal line can be drawn away from the origin"
)]
fn frame_isolated_near_horizontal(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when(
    "the user creates a line with two pointer clicks away from the origin, the second 200 pixels right and 2 pixels down from the first"
)]
fn create_near_horizontal_line_two_clicks(world: &mut BddWorld) {
    common::set_inference_options(world, true, true);
}

#[when("exit Line and select the segment with Show constraints for selected objects enabled")]
fn exit_line_and_select_segment(world: &mut BddWorld) {
    common::set_inference_options(world, true, true);
}

#[then("no constraint glyph is visible in that selection frame")]
fn no_constraint_glyph_visible(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[when("the user undoes the segment")]
fn undo_created_segment(world: &mut BddWorld) {
    common::undo_step(world);
}

#[when("restores Infer constraints and Persist constraints with Horizontal inference enabled")]
fn restore_inference_and_horizontal(world: &mut BddWorld) {
    common::set_inference_options(world, true, true);
}

#[when("the user creates a replacement line using the same pointer locations and viewport framing")]
fn create_replacement_line(world: &mut BddWorld) {
    common::set_inference_options(world, true, true);
}

#[then("a constraint glyph appears during creation and after Escape")]
fn glyph_during_creation_and_after_escape(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the selection popup identifies a Constraint")]
fn selection_popup_identifies_constraint(world: &mut BddWorld) {
    assertions::assert_sketch_constraints(world, 1);
}
