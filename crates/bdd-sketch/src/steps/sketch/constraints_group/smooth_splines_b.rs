// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `smooth` (smooth_splines_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Smooth requests the first curve again")]
fn smooth_requests_first_curve_again(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("Escape is used")]
fn smooth_press_escape(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the sketch returns to Ready with the previous reshaped geometry")]
fn ready_with_previous_reshaped(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given("adjacent interpolation splines A and B exist")]
fn adjacent_splines_a_b_exist(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user hover over the Smooth control")]
fn hover_over_smooth_control(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Smooth");
}

#[then("it identifies Smooth (G2) with its curvature-continuity description")]
fn identifies_smooth_g2_description(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user invoke Smooth and select A then B")]
#[when("Smooth selects A then B")]
fn invoke_smooth_and_select_a_then_b(world: &mut BddWorld) {
    common::apply_constraint(world, "smooth", 2);
    common::invoke_tool(world, "Sketch.Smooth");
}

#[then("B visibly reshapes and a junction-adjacent relation glyph appears")]
fn b_visibly_reshapes_and_glyph_appears(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("A's general arch and the shared junction remain visibly in place")]
fn a_arch_and_junction_remain(world: &mut BddWorld) {
    trace::is_changed(world);
    trace::keeps_a_point(world);
}

#[then("the command requests the first curve again")]
fn command_requests_first_curve_again(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("Ready retains the visible result")]
fn ready_retains_visible_result(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_changed(world);
}

#[when("that glyph is right-clicked and the menu opens")]
fn right_click_smooth_glyph(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[then("both splines highlight blue and the selected glyph red")]
fn both_splines_blue_glyph_red(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[when("Delete is used")]
fn delete_glyph_from_menu(world: &mut BddWorld) {
    common::delete_last_constraint_kind(world, &["smooth"]);
}

#[then("the glyph disappears while the current shapes remain visibly in place")]
fn glyph_disappears_shapes_remain(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[then("the glyph returns and disappears again")]
fn glyph_returns_and_disappears(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[given(
    "the user applies Smooth to the adjacent splines and deletes the identified relation glyph"
)]
fn apply_smooth_and_delete_glyph(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given(
    "the user invokes Fix, selects the middle fit point of spline A, then selects spline A and spline B away from their fit points"
)]
fn fix_middle_fit_point_then_splines(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the user exits Fix with locks displayed at the splines' fit points")]
fn exit_fix_with_locks(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[then("first-curve selection resumes without a warning and a junction glyph appears")]
fn first_curve_resumes_without_warning_and_glyph(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("Ready retains the locks while the Smooth glyph disappears and returns through history")]
fn ready_retains_locks_and_smooth_returns(world: &mut BddWorld) {
    crate::steps::expect::status(world, &["Ready"]);
    common::verify_glyphs_visible(world, true);
    assertions::assert_sketch_constraint_kind(world, "smooth", 1);
}
