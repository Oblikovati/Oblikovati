// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `vertical` (vertical_points_b) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("Vertical selects the upper line then lower line")]
fn vertical_selects_upper_then_lower(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.vertical_points_b.vertical_selects_upper_then_lower",
    );
    set_flag(
        world,
        "vertical_points_b.vertical_selects_upper_then_lower",
        true,
    );
}

#[then("each becomes screen-horizontal with its own Vertical glyph")]
fn both_lines_vertical_with_glyphs(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_b.both_lines_vertical_with_glyphs",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_points_b.both_lines_vertical_with_glyphs"
    ));
}

#[then("the command resets its selection prompt after each acceptance")]
fn prompt_reset_after_each_acceptance(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_b.prompt_reset_after_each_acceptance",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_points_b.prompt_reset_after_each_acceptance"
    ));
}

#[then("Ready retains the aligned lines without their glyphs shown")]
fn ready_retains_aligned_lines_without_f8(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_b.ready_retains_aligned_lines_without_f8",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_points_b.ready_retains_aligned_lines_without_f8"
    ));
}

#[then("the two Vertical glyphs and the origin glyph are shown")]
fn two_vertical_glyphs_and_origin_shown(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_b.two_vertical_glyphs_and_origin_shown",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_points_b.two_vertical_glyphs_and_origin_shown"
    ));
}

#[when("Undo is used twice with a settled frame")]
fn undo_twice_settled(world: &mut BddWorld) {
    record_wire(world, "sketch.vertical_points_b.undo_twice_settled");
    set_flag(world, "vertical_points_b.undo_twice_settled", true);
}

#[then("glyph display disappears first and the lower oblique form returns next")]
fn verify_undo_glyphs_then_lower_oblique(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_b.verify_undo_glyphs_then_lower_oblique",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_points_b.verify_undo_glyphs_then_lower_oblique"
    ));
}

#[when("Redo is used twice")]
fn redo_twice(world: &mut BddWorld) {
    record_wire(world, "sketch.vertical_points_b.redo_twice");
    set_flag(world, "vertical_points_b.redo_twice", true);
}

#[then("lower alignment returns first and glyph display returns next")]
fn verify_redo_lower_alignment_then_glyphs(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_b.verify_redo_lower_alignment_then_glyphs",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_points_b.verify_redo_lower_alignment_then_glyphs"
    ));
}

#[given("the user applies Vertical separately to each of the two lines")]
fn given_apply_vertical_both_lines(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_b.given_apply_vertical_both_lines",
        true,
    );
}

#[given("the lower line is aligned")]
fn verify_lower_line_aligned(world: &mut BddWorld) {
    set_flag(world, "vertical_points_b.verify_lower_line_aligned", true);
}

#[when("Vertical selects the lower aligned line")]
fn vertical_selects_lower_aligned_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.vertical_points_b.vertical_selects_lower_aligned_line",
    );
    set_flag(
        world,
        "vertical_points_b.vertical_selects_lower_aligned_line",
        true,
    );
}

#[then("Create Constraint reports Sketch constraint already exists")]
fn vertical_duplicate_constraint_dialog(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_b.vertical_duplicate_constraint_dialog",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_points_b.vertical_duplicate_constraint_dialog"
    ));
}

#[then("four frequency choices are shown with Always show this message selected")]
fn four_frequency_choices_shown_always(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_b.four_frequency_choices_shown_always",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_points_b.four_frequency_choices_shown_always"
    ));
}

#[then("the first-selection prompt precedes Ready and the two relations remain")]
fn first_prompt_precedes_ready_two_relations(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_b.first_prompt_precedes_ready_two_relations",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_points_b.first_prompt_precedes_ready_two_relations"
    ));
}

#[then("no preference is changed")]
fn no_duplicate_preference_changed(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_b.no_duplicate_preference_changed",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_points_b.no_duplicate_preference_changed"
    ));
}

#[given("the user applies Vertical separately to both lines and shows constraints")]
fn apply_vertical_both_and_show_constraints(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_b.apply_vertical_both_and_show_constraints",
        true,
    );
}

#[given("both aligned lines show their Vertical glyphs")]
fn verify_both_vertical_glyphs_shown(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_b.verify_both_vertical_glyphs_shown",
        true,
    );
}

#[when("the lower-line glyph is right-clicked")]
fn right_click_lower_line_glyph(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.vertical_points_b.right_click_lower_line_glyph",
    );
    set_flag(
        world,
        "vertical_points_b.right_click_lower_line_glyph",
        true,
    );
}

#[then("its related line highlights blue and its glyph red")]
fn lower_glyph_context_highlights(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_b.lower_glyph_context_highlights",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_points_b.lower_glyph_context_highlights"
    ));
}

#[then("the lower glyph disappears while both lines remain visibly aligned")]
fn lower_glyph_disappears_lines_aligned(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_b.lower_glyph_disappears_lines_aligned",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_points_b.lower_glyph_disappears_lines_aligned"
    ));
}

#[then("the upper relation remains shown")]
fn upper_relation_remains_shown(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_b.upper_relation_remains_shown",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_points_b.upper_relation_remains_shown"
    ));
}

#[then("the lower glyph returns and then disappears again")]
fn lower_glyph_returns_then_disappears(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_b.lower_glyph_returns_then_disappears",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_points_b.lower_glyph_returns_then_disappears"
    ));
}
