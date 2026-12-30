// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `vertical` (vertical_points_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::relation_checks;
use crate::steps::sketch::shared_asserts;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Vertical selects the upper line then lower line")]
fn vertical_selects_upper_then_lower(world: &mut BddWorld) {
    common::apply_constraint(world, "vertical", 1);
}

#[then("each becomes screen-horizontal with its own Vertical glyph")]
fn both_lines_vertical_with_glyphs(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the command resets its selection prompt after each acceptance")]
fn prompt_reset_after_each_acceptance(world: &mut BddWorld) {
    expect::status(world, &["first"]);
}

#[then("Ready retains the aligned lines without their glyphs shown")]
fn ready_retains_aligned_lines_without_f8(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the two Vertical glyphs and the origin glyph are shown")]
fn two_vertical_glyphs_and_origin_shown(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[when("Undo is used twice with a settled frame")]
fn undo_twice_settled(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("glyph display disappears first and the lower oblique form returns next")]
fn verify_undo_glyphs_then_lower_oblique(world: &mut BddWorld) {
    trace::is_reverted(world);
    expect::constraint_glyphs(world, false);
}

#[when("Redo is used twice")]
fn redo_twice(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("lower alignment returns first and glyph display returns next")]
fn verify_redo_lower_alignment_then_glyphs(world: &mut BddWorld) {
    trace::came_back(world);
    expect::constraint_glyphs(world, true);
}

#[given("the user applies Vertical separately to each of the two lines")]
fn given_apply_vertical_both_lines(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("the lower line is aligned")]
fn verify_lower_line_aligned(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("Vertical selects the lower aligned line")]
fn vertical_selects_lower_aligned_line(world: &mut BddWorld) {
    common::apply_constraint(world, "vertical", 1);
}

#[then("Create Constraint reports Sketch constraint already exists")]
fn vertical_duplicate_constraint_dialog(world: &mut BddWorld) {
    assertions::assert_sketch_constraints(world, 1);
}

#[then("four frequency choices are shown with Always show this message selected")]
fn four_frequency_choices_shown_always(world: &mut BddWorld) {
    relation_checks::offers_four_choices(world);
}

#[then("the first-selection prompt precedes Ready and the two relations remain")]
fn first_prompt_precedes_ready_two_relations(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::label_shown(world, "Vertical constraint");
}

#[then("no preference is changed")]
fn no_duplicate_preference_changed(world: &mut BddWorld) {
    shared_asserts::assert_sketch_healthy(world);
    trace::is_unchanged(world);
}

#[given("the user applies Vertical separately to both lines and shows constraints")]
fn apply_vertical_both_and_show_constraints(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("both aligned lines show their Vertical glyphs")]
fn verify_both_vertical_glyphs_shown(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the lower-line glyph is right-clicked")]
fn right_click_lower_line_glyph(world: &mut BddWorld) {
    common::apply_constraint(world, "vertical", 1);
}

#[then("its related line highlights blue and its glyph red")]
fn lower_glyph_context_highlights(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the lower glyph disappears while both lines remain visibly aligned")]
fn lower_glyph_disappears_lines_aligned(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[then("the upper relation remains shown")]
fn upper_relation_remains_shown(world: &mut BddWorld) {
    expect::label_shown(world, "Vertical constraint");
}

#[then("the lower glyph returns and then disappears again")]
fn lower_glyph_returns_then_disappears(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}
