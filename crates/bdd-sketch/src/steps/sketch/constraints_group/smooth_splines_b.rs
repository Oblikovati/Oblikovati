// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `smooth` (smooth_splines_b) Cucumber steps (#4306).

use super::{common, relation_flow, relation_tool, smooth_tool};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::round_tool;
use crate::steps::sketch::pick::Target;
use crate::steps::sketch::shared_asserts::entity_points_cm;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Smooth requests the first curve again")]
fn smooth_requests_first_curve_again(world: &mut BddWorld) {
    smooth_tool::asks_again(world);
}

#[when("Escape is used")]
fn smooth_press_escape(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the sketch returns to Ready with the previous reshaped geometry")]
fn ready_with_previous_reshaped(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_unchanged(world);
    smooth_tool::is_related(world);
}

#[given("adjacent interpolation splines A and B exist")]
fn adjacent_splines_a_b_exist(world: &mut BddWorld) {
    smooth_tool::has_corner(world, true);
}

#[when("the user hover over the Smooth control")]
fn hover_over_smooth_control(world: &mut BddWorld) {
    smooth_tool::hover_button(world);
}

#[then("it identifies Smooth (G2) with its curvature-continuity description")]
fn identifies_smooth_g2_description(world: &mut BddWorld) {
    expect::text_shown(world, &[smooth_tool::LABEL, "curvature-continuous"]);
}

#[when("the user invoke Smooth and select A then B")]
#[when("Smooth selects A then B")]
fn invoke_smooth_and_select_a_then_b(world: &mut BddWorld) {
    smooth_tool::select(world, 2);
}

#[then("B visibly reshapes and a junction-adjacent relation glyph appears")]
fn b_visibly_reshapes_and_glyph_appears(world: &mut BddWorld) {
    smooth_tool::is_related(world);
    smooth_tool::reshapes(world, 1, true);
}

#[then("A's general arch and the shared junction remain visibly in place")]
fn a_arch_and_junction_remain(world: &mut BddWorld) {
    // The second curve starts at the join, thus the join is in its place too.
    smooth_tool::is_smooth(world, 1);
}

#[then("the command requests the first curve again")]
fn command_requests_first_curve_again(world: &mut BddWorld) {
    smooth_tool::asks_again(world);
}

#[then("Ready retains the visible result")]
fn ready_retains_visible_result(world: &mut BddWorld) {
    relation_flow::last_relation_remains(world);
    smooth_tool::is_smooth(world, 1);
}

#[when("that glyph is right-clicked and the menu opens")]
fn right_click_smooth_glyph(world: &mut BddWorld) {
    smooth_tool::open_mark_menu(world);
}

#[then("both splines highlight blue and the selected glyph red")]
fn both_splines_blue_glyph_red(world: &mut BddWorld) {
    let targets = smooth_tool::far_targets(world);
    relation_tool::is_highlighted(world, smooth_tool::TOOL, &targets);
}

#[when("Delete is used")]
fn delete_glyph_from_menu(world: &mut BddWorld) {
    relation_tool::delete(world);
}

#[then("the glyph disappears while the current shapes remain visibly in place")]
fn glyph_disappears_shapes_remain(world: &mut BddWorld) {
    relation_flow::has(world, smooth_tool::TOOL, 0);
    relation_flow::mark_is_there(world, smooth_tool::TOOL, false);
    trace::is_unchanged(world);
}

#[then("the glyph returns and disappears again")]
fn glyph_returns_and_disappears(world: &mut BddWorld) {
    relation_flow::came_in_turn(world, smooth_tool::TOOL, [1, 0]);
    relation_flow::mark_is_there(world, smooth_tool::TOOL, false);
}

#[given(
    "the user applies Smooth to the adjacent splines and deletes the identified relation glyph"
)]
fn apply_smooth_and_delete_glyph(world: &mut BddWorld) {
    smooth_tool::relate_and_leave(world);
    smooth_tool::open_mark_menu(world);
    relation_tool::delete(world);
    relation_flow::has(world, smooth_tool::TOOL, 0);
}

#[given(
    "the user invokes Fix, selects the middle fit point of spline A, then selects spline A and spline B away from their fit points"
)]
fn fix_middle_fit_point_then_splines(world: &mut BddWorld) {
    smooth_tool::look(world);
    let [a, b] = smooth_tool::targets(world);
    let middle = Target::At(entity_points_cm(&smooth_tool::curves(world)[0])[1]);
    relation_tool::select(world, "Fix", &[middle, a, b]);
    smooth_tool::fit_points_are_fixed(world);
}

#[given("the user exits Fix with locks displayed at the splines' fit points")]
fn exit_fix_with_locks(world: &mut BddWorld) {
    round_tool::leave(world);
    relation_flow::mark_is_there(world, "Fix", true);
}

#[then("first-curve selection resumes without a warning and a junction glyph appears")]
fn first_curve_resumes_without_warning_and_glyph(world: &mut BddWorld) {
    smooth_tool::asks_again(world);
    smooth_tool::is_related(world);
    smooth_tool::has_corner(world, false);
}

#[then("Ready retains the locks while the Smooth glyph disappears and returns through history")]
fn ready_retains_locks_and_smooth_returns(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    relation_flow::came_in_turn(world, smooth_tool::TOOL, [0, 1]);
    relation_flow::mark_is_there(world, smooth_tool::TOOL, true);
    smooth_tool::fit_points_are_fixed(world);
}
