// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `horizontal` (horizontal_targets_a) Cucumber steps (#4306).

use super::relation_flow::{self, Slope};
use super::vertical_targets::{LEVEL_END, OBLIQUE_END};
use super::{common, relation_tool};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{line_tool, round_tool};
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

const HORIZONTAL: &str = "Horizontal";

/// The first end of the major axis of the oblique ellipse.
fn ellipse_end(world: &BddWorld) -> Target {
    let [x, y] = relation_tool::center_of(world, "ellipse");
    Target::At([x + OBLIQUE_END[0], y + OBLIQUE_END[1]])
}

#[given(
    "a writable copy of `fixtures/cad/horizontal/fixed-oblique-line.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_fixed_oblique_line(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/horizontal/fixed-oblique-line.opd");
}

#[given("the independent oblique line has both endpoints fixed")]
fn verify_fixed_oblique_line(world: &mut BddWorld) {
    relation_flow::line_is(world, 0, Slope::Oblique);
    relation_flow::has(world, "Fix", 2);
}

#[when("the user invoke Horizontal and select the line interior away from its midpoint")]
fn horizontal_select_fixed_interior(world: &mut BddWorld) {
    let line = line_tool::curve(world, 0);
    relation_tool::select(world, HORIZONTAL, &[line]);
}

#[then(
    "the constraint dialog reports that reference or fixed geometry cannot be constrained or dimensioned"
)]
#[then(
    "the settled Create Constraint dialog reports Cannot constrain or dimension reference or fixed geometry"
)]
fn fixed_geometry_dialog_shown(world: &mut BddWorld) {
    super::parallel_core_a::fixed_geometry_is_refused(world);
}

#[when("Horizontal selects near its midpoint")]
fn horizontal_select_midpoint(world: &mut BddWorld) {
    let middle = line_tool::middle(world, 0);
    relation_tool::select(world, HORIZONTAL, &[middle]);
}

#[when("Escape cancels and Horizontal selects its interior away from midpoint")]
fn escape_and_select_interior(world: &mut BddWorld) {
    round_tool::leave(world);
    horizontal_select_fixed_interior(world);
}

#[then("the first-selection prompt returns with the line visibly unchanged")]
fn first_prompt_line_unchanged(world: &mut BddWorld) {
    relation_tool::asks_first(world);
    trace::is_unchanged(world);
}

#[given("a rotated ellipse has an oblique major axis in the RIGHT view")]
fn verify_rotated_ellipse(world: &mut BddWorld) {
    expect::sketch_has(world, "ellipse", 1);
    pick::look_at_sketch(world);
    relation_flow::ellipse_reaches(world, OBLIQUE_END, true);
}

#[when("Horizontal hovers its upper extremity")]
fn horizontal_hovers_ellipse(world: &mut BddWorld) {
    relation_tool::open(world, HORIZONTAL);
    let end = ellipse_end(world);
    pick::hover(world, end);
}

#[then("the ellipse highlights green with a dashed major-axis preview")]
fn ellipse_hover_and_axis_preview(world: &mut BddWorld) {
    let [x, y] = relation_tool::center_of(world, "ellipse");
    let [along, up] = OBLIQUE_END;
    pick::target_is_green(world, Target::At([x - along, y - up]));
    relation_flow::has_dashed_axis(world, OBLIQUE_END);
}

#[when("the ellipse is selected and Escape exits")]
fn select_ellipse_and_escape(world: &mut BddWorld) {
    let end = ellipse_end(world);
    pick::click(world, end);
    relation_flow::has(world, HORIZONTAL, 1);
    relation_flow::marks_are(world, HORIZONTAL, 1);
    round_tool::leave(world);
}

#[then("its major axis appears screen-vertical with an orientation glyph")]
fn ellipse_aligned_with_glyph(world: &mut BddWorld) {
    relation_flow::ellipse_reaches(world, LEVEL_END, true);
    relation_flow::ellipse_reaches(world, OBLIQUE_END, false);
    relation_tool::marks_are_shown(world, HORIZONTAL, 1);
}

#[when("Undo then Redo are used")]
fn undo_then_redo(world: &mut BddWorld) {
    relation_flow::undo_then_redo(world);
}

#[then("its oblique form returns followed by its aligned form and glyph")]
fn ellipse_oblique_then_aligned(world: &mut BddWorld) {
    relation_flow::came_in_turn(world, HORIZONTAL, [0, 1]);
    relation_flow::ellipse_reaches(world, LEVEL_END, true);
}

#[given("an oblique segment in the RIGHT view")]
fn verify_oblique_segment(world: &mut BddWorld) {
    relation_flow::line_is(world, 0, Slope::Oblique);
}

#[when("Horizontal selects its interior")]
fn horizontal_select_line_interior(world: &mut BddWorld) {
    let line = line_tool::curve(world, 0);
    relation_flow::relate(world, HORIZONTAL, &[line]);
}

#[then("it reorients screen-vertical with a Horizontal glyph and resets the selection prompt")]
fn line_reorients_and_resets(world: &mut BddWorld) {
    relation_flow::line_is(world, 0, Slope::Upright);
    relation_flow::marks_are(world, HORIZONTAL, 1);
    relation_tool::asks_first(world);
}

#[then("Ready returns and the before and after forms are restored")]
fn ready_before_and_after_restored(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    relation_flow::came_in_turn(world, HORIZONTAL, [0, 1]);
    relation_flow::line_was_oblique(world, 0);
    relation_flow::line_is(world, 0, Slope::Upright);
}

#[when("Horizontal selects that aligned line")]
fn horizontal_select_aligned_line(world: &mut BddWorld) {
    trace::note_start(world);
    let line = line_tool::curve(world, 0);
    relation_tool::select(world, HORIZONTAL, &[line]);
}
