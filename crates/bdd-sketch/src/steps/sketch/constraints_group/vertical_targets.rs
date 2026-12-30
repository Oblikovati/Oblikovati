// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `vertical` (vertical_targets) Cucumber steps (#4306).

use super::relation_flow::{self, Slope};
use super::vertical_fixtures::VERTICAL;
use super::{common, relation_tool};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{line_tool, round_tool};
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// From the center of the ellipse in `right-targets.opd` to an end of its major axis, in
/// centimeters: before a relation, with Vertical, and with Horizontal.
pub(super) const OBLIQUE_END: [f64; 2] = [0.8, 0.6];
pub(super) const UPRIGHT_END: [f64; 2] = [0.0, 1.0];
pub(super) const LEVEL_END: [f64; 2] = [1.0, 0.0];
/// The number of the line that the user draws beside the two lines of the fixture.
const DRAWN: usize = 2;
/// The ends of that line, away from the other geometry, in centimeters.
const NEW_LINE: [[f64; 2]; 2] = [[3.0, 0.2], [4.1, 1.7]];

/// Draw a line with two clicks. The new state is the start for the next checks.
fn draw_oblique_line(world: &mut BddWorld) {
    pick::look_at_area(world, [2.0, 1.0], 5.0);
    common::invoke_tool(world, "Sketch.Line");
    for end in NEW_LINE {
        pick::click(world, Target::At(end));
    }
    round_tool::leave(world);
    expect::sketch_has(world, "line", DRAWN + 1);
    relation_flow::line_is(world, DRAWN, Slope::Oblique);
    trace::note_start(world);
}

/// The two lines of the fixture keep their Horizontal relations and are level in the FRONT view.
fn horizontal_lines_are_level(world: &BddWorld) {
    relation_flow::has(world, "Horizontal", 2);
    for number in 0..2 {
        relation_flow::line_is(world, number, Slope::Level);
    }
}

#[given("the independent ellipse is oblique")]
fn verify_independent_ellipse_oblique(world: &mut BddWorld) {
    expect::sketch_has(world, "ellipse", 1);
    pick::look_at_sketch(world);
    relation_flow::ellipse_reaches(world, OBLIQUE_END, true);
}

#[when("Vertical hovers near its first axis endpoint")]
fn vertical_hovers_ellipse_axis(world: &mut BddWorld) {
    relation_tool::open(world, VERTICAL);
    let [x, y] = relation_tool::center_of(world, "ellipse");
    pick::hover(world, Target::At([x + OBLIQUE_END[0], y + OBLIQUE_END[1]]));
}

#[when("that preview is selected and Escape exits")]
fn select_preview_and_escape(world: &mut BddWorld) {
    let [x, y] = relation_tool::center_of(world, "ellipse");
    let end = Target::At([x + OBLIQUE_END[0], y + OBLIQUE_END[1]]);
    pick::click(world, end);
    relation_flow::has(world, VERTICAL, 1);
    relation_flow::marks_are(world, VERTICAL, 1);
    round_tool::leave(world);
}

#[then("the major axis appears screen-horizontal with a Vertical glyph")]
fn ellipse_major_axis_vertical_with_glyph(world: &mut BddWorld) {
    relation_flow::ellipse_reaches(world, UPRIGHT_END, true);
    relation_flow::ellipse_reaches(world, OBLIQUE_END, false);
}

#[then("Ready returns with the result retained")]
fn ready_with_ellipse_result_retained(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    relation_flow::has(world, VERTICAL, 1);
}

#[then("the oblique form returns followed by the aligned form and glyph")]
fn ellipse_oblique_then_vertical_aligned(world: &mut BddWorld) {
    relation_flow::came_in_turn(world, VERTICAL, [0, 1]);
    relation_flow::ellipse_reaches(world, UPRIGHT_END, true);
    relation_tool::marks_are_shown(world, VERTICAL, 1);
}

#[given("it contains two Horizontal-constrained lines")]
fn verify_two_horizontal_front_lines(world: &mut BddWorld) {
    horizontal_lines_are_level(world);
}

#[when("an independent oblique line is created")]
fn when_create_independent_oblique_line(world: &mut BddWorld) {
    draw_oblique_line(world);
}

#[then("that line becomes screen-vertical with a Vertical glyph")]
fn created_line_becomes_vertical_with_glyph(world: &mut BddWorld) {
    relation_flow::line_is(world, DRAWN, Slope::Upright);
    relation_flow::marks_are(world, VERTICAL, 1);
}

#[then("the line returns oblique and then becomes vertical again")]
fn line_returns_oblique_then_vertical(world: &mut BddWorld) {
    relation_flow::came_in_turn(world, VERTICAL, [0, 1]);
    relation_flow::line_was_oblique(world, DRAWN);
    relation_flow::line_is(world, DRAWN, Slope::Upright);
}

#[then("the existing Horizontal lines remain in place")]
fn existing_horizontal_lines_remain(world: &mut BddWorld) {
    horizontal_lines_are_level(world);
    trace::has_moved(world, 1);
}

#[given("the upper line already has Horizontal")]
fn verify_upper_line_has_horizontal(world: &mut BddWorld) {
    horizontal_lines_are_level(world);
}

#[then("Adding this constraint will over-constrain the sketch is displayed")]
fn over_constrain_dialog_displayed(world: &mut BddWorld) {
    let reason = "Adding this constraint will over-constrain the sketch";
    expect::text_shown(world, &["Create Constraint", reason]);
}

#[then("Ready returns with the prior geometry retained")]
fn ready_returns_prior_geometry_retained(world: &mut BddWorld) {
    relation_flow::ended_unchanged(world, VERTICAL, 0);
    horizontal_lines_are_level(world);
}

#[given("the user creates an independent oblique line and applies Vertical to it")]
fn given_create_oblique_line_and_apply_vertical(world: &mut BddWorld) {
    draw_oblique_line(world);
    let line = line_tool::curve(world, DRAWN);
    relation_flow::relate_and_leave(world, VERTICAL, &[line]);
}

#[given(
    "the sketch contains two Horizontal-constrained lines and the new line with a Vertical relation"
)]
fn verify_two_horizontal_and_one_vertical(world: &mut BddWorld) {
    horizontal_lines_are_level(world);
    relation_flow::line_is(world, DRAWN, Slope::Upright);
}

#[when("the sketch is finished and the document is saved")]
fn finish_sketch_and_save_document(world: &mut BddWorld) {
    common::finish_and_save(world);
}

#[when("the document is closed and reopened in the same session")]
fn close_and_reopen_same_session(world: &mut BddWorld) {
    common::close_and_reopen(world, "Sketch1");
    common::set_view_orientation(world, "FRONT");
    trace::note_start(world);
}

#[then("the new line remains vertical in FRONT view")]
fn reopened_new_line_remains_vertical(world: &mut BddWorld) {
    relation_flow::line_is(world, DRAWN, Slope::Upright);
    relation_flow::has(world, VERTICAL, 1);
}

#[when("Vertical selects that line")]
fn vertical_selects_reopened_line(world: &mut BddWorld) {
    let line = line_tool::curve(world, DRAWN);
    relation_tool::select(world, VERTICAL, &[line]);
}

#[then("the sketch returns Ready with all three lines retained")]
fn sketch_returns_ready_three_lines(world: &mut BddWorld) {
    relation_flow::ended_unchanged(world, VERTICAL, 1);
    horizontal_lines_are_level(world);
}
