// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `vertical` (vertical_points_b) Cucumber steps (#4306).

use super::relation_flow::{self, Slope};
use super::vertical_fixtures::VERTICAL;
use super::{common, relation_tool};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{line_tool, round_tool};
use crate::steps::sketch::{pick, relation_checks, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The numbers of the two lines in the fixture.
const UPPER: usize = 0;
const LOWER: usize = 1;

/// Vertical is along the model axis Z, and the RIGHT view shows this axis level.
fn both_are_level(world: &BddWorld) {
    relation_flow::line_is(world, UPPER, Slope::Level);
    relation_flow::line_is(world, LOWER, Slope::Level);
}

#[when("Vertical selects the upper line then lower line")]
fn vertical_selects_upper_then_lower(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    relation_flow::relate_each_line(world, VERTICAL, &[UPPER, LOWER]);
}

#[then("each becomes screen-horizontal with its own Vertical glyph")]
fn both_lines_vertical_with_glyphs(world: &mut BddWorld) {
    both_are_level(world);
    relation_flow::marks_are(world, VERTICAL, 2);
}

#[then("the command resets its selection prompt after each acceptance")]
fn prompt_reset_after_each_acceptance(world: &mut BddWorld) {
    // The step before saw this prompt also between the two lines.
    relation_tool::asks_first(world);
}

#[then("Ready retains the aligned lines without their glyphs shown")]
fn ready_retains_aligned_lines_without_f8(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    both_are_level(world);
    relation_flow::marks_are(world, VERTICAL, 0);
}

#[then("the two Vertical glyphs and the origin glyph are shown")]
fn two_vertical_glyphs_and_origin_shown(world: &mut BddWorld) {
    relation_flow::marks_are(world, VERTICAL, 2);
    relation_flow::marks_are(world, "Projected", 1);
}

#[when("Undo is used twice with a settled frame")]
fn undo_twice_settled(world: &mut BddWorld) {
    common::undo_step(world);
    expect::constraint_glyphs(world, false);
    both_are_level(world);
    relation_flow::has(world, VERTICAL, 2);
    common::undo_step(world);
}

#[then("glyph display disappears first and the lower oblique form returns next")]
fn verify_undo_glyphs_then_lower_oblique(world: &mut BddWorld) {
    relation_flow::has(world, VERTICAL, 1);
    relation_flow::line_is(world, UPPER, Slope::Level);
    relation_flow::line_is(world, LOWER, Slope::Oblique);
    expect::constraint_glyphs(world, false);
}

#[when("Redo is used twice")]
fn redo_twice(world: &mut BddWorld) {
    common::redo_step(world);
    relation_flow::has(world, VERTICAL, 2);
    both_are_level(world);
    expect::constraint_glyphs(world, false);
    common::redo_step(world);
}

#[then("lower alignment returns first and glyph display returns next")]
fn verify_redo_lower_alignment_then_glyphs(world: &mut BddWorld) {
    expect::constraint_glyphs(world, true);
    relation_flow::marks_are(world, VERTICAL, 2);
    both_are_level(world);
}

#[given("the user applies Vertical separately to each of the two lines")]
fn given_apply_vertical_both_lines(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    relation_flow::relate_each_line(world, VERTICAL, &[UPPER, LOWER]);
    round_tool::leave(world);
}

#[given("the lower line is aligned")]
fn verify_lower_line_aligned(world: &mut BddWorld) {
    relation_flow::line_is(world, LOWER, Slope::Level);
}

#[when("Vertical selects the lower aligned line")]
fn vertical_selects_lower_aligned_line(world: &mut BddWorld) {
    trace::note_start(world);
    let line = line_tool::curve(world, LOWER);
    relation_tool::select(world, VERTICAL, &[line]);
}

#[then("Create Constraint reports Sketch constraint already exists")]
fn vertical_duplicate_constraint_dialog(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Create Constraint", "Sketch constraint already exists"],
    );
}

#[then("four frequency choices are shown with Always show this message selected")]
fn four_frequency_choices_shown_always(world: &mut BddWorld) {
    relation_checks::offers_four_choices(world);
}

#[then("the first-selection prompt precedes Ready and the two relations remain")]
fn first_prompt_precedes_ready_two_relations(world: &mut BddWorld) {
    relation_flow::ended_unchanged(world, VERTICAL, 2);
}

#[then("no preference is changed")]
fn no_duplicate_preference_changed(world: &mut BddWorld) {
    let line = line_tool::curve(world, LOWER);
    relation_flow::is_asked_again(world, VERTICAL, &[line]);
}

#[given("the user applies Vertical separately to both lines and shows constraints")]
fn apply_vertical_both_and_show_constraints(world: &mut BddWorld) {
    given_apply_vertical_both_lines(world);
    common::tap_key_step(world, "F8");
}

#[given("both aligned lines show their Vertical glyphs")]
fn verify_both_vertical_glyphs_shown(world: &mut BddWorld) {
    both_are_level(world);
    relation_flow::marks_are(world, VERTICAL, 2);
}

#[when("the lower-line glyph is right-clicked")]
fn right_click_lower_line_glyph(world: &mut BddWorld) {
    relation_flow::open_mark_menu_at_line(world, VERTICAL, LOWER);
}

#[then("its related line highlights blue and its glyph red")]
fn lower_glyph_context_highlights(world: &mut BddWorld) {
    relation_flow::lines_are_selected(world, &[LOWER]);
    relation_flow::selected_marks_are(world, VERTICAL, 1);
}

#[then("the lower glyph disappears while both lines remain visibly aligned")]
fn lower_glyph_disappears_lines_aligned(world: &mut BddWorld) {
    relation_flow::marks_are(world, VERTICAL, 1);
    trace::is_unchanged(world);
    both_are_level(world);
}

#[then("the upper relation remains shown")]
fn upper_relation_remains_shown(world: &mut BddWorld) {
    relation_flow::has(world, VERTICAL, 1);
    relation_flow::open_mark_menu_at_line(world, VERTICAL, UPPER);
    relation_flow::lines_are_selected(world, &[UPPER]);
    common::tap_key_step(world, "Escape");
}

#[then("the lower glyph returns and then disappears again")]
fn lower_glyph_returns_then_disappears(world: &mut BddWorld) {
    relation_flow::came_in_turn(world, VERTICAL, [2, 1]);
    relation_flow::marks_are(world, VERTICAL, 1);
}
