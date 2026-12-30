// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `symmetric` (symmetric_lines_a) Cucumber steps (#4306).

use super::relation_flow::{self, Slope};
use super::relation_tool;
use super::symmetric_tool::{self, MARKS, SYMMETRIC};
use crate::steps::sketch::dimensions_group::line_tool;
use crate::steps::sketch::{pick, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The numbers of the lines in the fixture: the lower level line, the descending line and the axis.
pub(super) const LOWER: usize = 0;
pub(super) const DESCENDING: usize = 1;
pub(super) const AXIS: usize = 2;

/// Make the lower line and the descending line symmetric about the axis, and end the command.
pub(super) fn relate_three_lines(world: &mut BddWorld) {
    let lines = [LOWER, DESCENDING, AXIS].map(|number| line_tool::curve(world, number));
    relation_flow::relate_and_leave(world, SYMMETRIC, &lines);
}

#[given(
    "the sketch contains a lower horizontal line, a separate descending line and an upper axis with a Vertical relation"
)]
fn three_lines_precondition(world: &mut BddWorld) {
    relation_flow::line_is(world, LOWER, Slope::Level);
    relation_flow::line_is(world, DESCENDING, Slope::Oblique);
    relation_flow::line_is(world, AXIS, Slope::Level);
    relation_flow::has(world, "Vertical", 1);
}

#[when("Symmetric selects lower line then separate oblique line")]
fn symmetric_selects_lower_and_oblique(world: &mut BddWorld) {
    let lower = line_tool::curve(world, LOWER);
    relation_tool::select(world, SYMMETRIC, &[lower]);
    relation_tool::asks_second(world);
    let descending = line_tool::curve(world, DESCENDING);
    pick::click(world, descending);
}

#[then("the prompts advance from second sketch element to symmetry line")]
fn prompts_advance_to_symmetry_line(world: &mut BddWorld) {
    // The step before saw the prompt for the second element.
    relation_tool::asks_second(world);
    relation_flow::lines_are_selected(world, &[LOWER, DESCENDING]);
    relation_flow::has(world, SYMMETRIC, 0);
}

#[when("the upper line is selected as axis")]
fn upper_line_selected_as_axis(world: &mut BddWorld) {
    let axis = line_tool::curve(world, AXIS);
    pick::click(world, axis);
}

#[then("the lower line rotates and relocates and three relation glyphs appear")]
fn lower_line_rotates_and_three_glyphs_appear(world: &mut BddWorld) {
    relation_flow::has(world, SYMMETRIC, 1);
    relation_flow::line_is(world, LOWER, Slope::Oblique);
    symmetric_tool::lines_are_mirrored(world, [LOWER, DESCENDING], AXIS);
    relation_flow::marks_are(world, SYMMETRIC, MARKS);
}

#[then("the command resets to first sketch element")]
fn command_resets_to_first_sketch_element(world: &mut BddWorld) {
    relation_tool::asks_first(world);
}

#[then("the earlier line arrangement returns")]
fn earlier_line_arrangement_returns(world: &mut BddWorld) {
    trace::is_reverted(world);
    relation_flow::line_is(world, LOWER, Slope::Level);
    relation_flow::has(world, SYMMETRIC, 0);
}

#[then("the accepted line arrangement returns")]
fn accepted_line_arrangement_returns(world: &mut BddWorld) {
    trace::came_back(world);
    relation_flow::has(world, SYMMETRIC, 1);
    symmetric_tool::lines_are_mirrored(world, [LOWER, DESCENDING], AXIS);
}

#[given(
    "the user applies Symmetric to the lower line, the other oblique line and the upper axis in this session"
)]
fn given_apply_three_line_symmetric(world: &mut BddWorld) {
    relate_three_lines(world);
}

#[given("the independent lines retain the accepted Symmetric relation")]
fn given_lines_retain_symmetric(world: &mut BddWorld) {
    relation_flow::has(world, SYMMETRIC, 1);
    symmetric_tool::lines_are_mirrored(world, [LOWER, DESCENDING], AXIS);
}

#[when("the isolated glyph is right-clicked")]
fn right_click_isolated_sym_glyph(world: &mut BddWorld) {
    // All three lines must stay visible beside the menu.
    pick::look_closer(world, 2.2);
    relation_flow::right_click_mark_at_line(world, SYMMETRIC, DESCENDING);
}

#[then("all three involved lines highlight blue and three Symmetric glyphs red")]
fn three_lines_blue_and_three_glyphs_red(world: &mut BddWorld) {
    relation_flow::lines_are_selected(world, &[LOWER, DESCENDING, AXIS]);
    relation_flow::selected_marks_are(world, SYMMETRIC, MARKS);
}

#[then("the three relation glyphs disappear while geometry stays visibly in place")]
fn three_glyphs_disappear_geometry_stays(world: &mut BddWorld) {
    relation_flow::has(world, SYMMETRIC, 0);
    relation_flow::marks_are(world, SYMMETRIC, 0);
    trace::is_unchanged(world);
}

#[then("the axis line retains its earlier Vertical glyph")]
fn axis_retains_vertical_glyph(world: &mut BddWorld) {
    relation_flow::marks_are(world, "Vertical", 1);
    relation_flow::has(world, "Vertical", 1);
}

#[then("the three Symmetric glyphs return and then disappear again")]
fn three_sym_glyphs_return_then_disappear(world: &mut BddWorld) {
    relation_flow::came_in_turn(world, SYMMETRIC, [1, 0]);
    relation_flow::marks_are(world, SYMMETRIC, 0);
}

#[given("the user invokes Symmetric and it requests its first sketch element")]
fn given_invoke_symmetric_first_element(world: &mut BddWorld) {
    relation_tool::open(world, SYMMETRIC);
}
