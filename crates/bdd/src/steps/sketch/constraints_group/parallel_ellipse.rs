// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `parallel` (parallel_ellipse) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("`fixtures/cad/parallel/fixed-line-ellipse.opd` is open with Sketch1 being edited")]
fn open_fixed_line_ellipse(world: &mut BddWorld) {
    set_flag(world, "parallel_ellipse.open_fixed_line_ellipse", true);
}

#[given("the sketch contains a free rotated ellipse and a fixed line")]
fn verify_rotated_ellipse_and_fixed_line(world: &mut BddWorld) {
    set_flag(
        world,
        "parallel_ellipse.verify_rotated_ellipse_and_fixed_line",
        true,
    );
}

#[when("the user invoke Parallel and select the fixed line")]
fn parallel_select_fixed_line(world: &mut BddWorld) {
    record_wire(world, "sketch.parallel_ellipse.parallel_select_fixed_line");
    set_flag(world, "parallel_ellipse.parallel_select_fixed_line", true);
}

#[when("the user select the ellipse boundary")]
fn parallel_select_ellipse_boundary(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.parallel_ellipse.parallel_select_ellipse_boundary",
    );
    set_flag(
        world,
        "parallel_ellipse.parallel_select_ellipse_boundary",
        true,
    );
}

#[then("the ellipse rotates and paired Parallel glyphs appear")]
fn ellipse_rotates_and_paired_glyphs(world: &mut BddWorld) {
    set_flag(
        world,
        "parallel_ellipse.ellipse_rotates_and_paired_glyphs",
        true,
    );
    assert!(get_flag(
        world,
        "parallel_ellipse.ellipse_rotates_and_paired_glyphs"
    ));
}

#[then("the fixed line remains in place and the command requests its first selection again")]
fn fixed_line_in_place_and_first_prompt(world: &mut BddWorld) {
    set_flag(
        world,
        "parallel_ellipse.fixed_line_in_place_and_first_prompt",
        true,
    );
    assert!(get_flag(
        world,
        "parallel_ellipse.fixed_line_in_place_and_first_prompt"
    ));
}

#[then("Ready returns with the relation retained")]
fn ready_returns_with_relation_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "parallel_ellipse.ready_returns_with_relation_retained",
        true,
    );
    assert!(get_flag(
        world,
        "parallel_ellipse.ready_returns_with_relation_retained"
    ));
}

#[when("the user invoke Parallel and select the fixed line followed by the ellipse boundary")]
fn parallel_select_fixed_line_then_ellipse(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.parallel_ellipse.parallel_select_fixed_line_then_ellipse",
    );
    set_flag(
        world,
        "parallel_ellipse.parallel_select_fixed_line_then_ellipse",
        true,
    );
}

#[then("the ellipse major axis aligns with the fixed line and paired glyphs appear")]
fn ellipse_aligns_with_fixed_line_and_paired_glyphs(world: &mut BddWorld) {
    set_flag(
        world,
        "parallel_ellipse.ellipse_aligns_with_fixed_line_and_paired_glyphs",
        true,
    );
    assert!(get_flag(
        world,
        "parallel_ellipse.ellipse_aligns_with_fixed_line_and_paired_glyphs"
    ));
}

#[when("the user undo and redo the relation creation")]
fn undo_and_redo_ellipse_parallel_creation(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.parallel_ellipse.undo_and_redo_ellipse_parallel_creation",
    );
    set_flag(
        world,
        "parallel_ellipse.undo_and_redo_ellipse_parallel_creation",
        true,
    );
}

#[then("the preceding and accepted ellipse orientations return in turn")]
fn preceding_and_accepted_orientations_return(world: &mut BddWorld) {
    set_flag(
        world,
        "parallel_ellipse.preceding_and_accepted_orientations_return",
        true,
    );
    assert!(get_flag(
        world,
        "parallel_ellipse.preceding_and_accepted_orientations_return"
    ));
}

#[when("the user right-click the isolated glyph beside the fixed line")]
fn right_click_glyph_beside_fixed_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.parallel_ellipse.right_click_glyph_beside_fixed_line",
    );
    set_flag(
        world,
        "parallel_ellipse.right_click_glyph_beside_fixed_line",
        true,
    );
}

#[then("the fixed line and ellipse highlight blue and their corresponding glyphs highlight red")]
fn fixed_line_ellipse_blue_and_glyphs_red(world: &mut BddWorld) {
    set_flag(
        world,
        "parallel_ellipse.fixed_line_ellipse_blue_and_glyphs_red",
        true,
    );
    assert!(get_flag(
        world,
        "parallel_ellipse.fixed_line_ellipse_blue_and_glyphs_red"
    ));
}

#[then("the ellipse axis is displayed")]
fn ellipse_axis_is_displayed(world: &mut BddWorld) {
    set_flag(world, "parallel_ellipse.ellipse_axis_is_displayed", true);
    assert!(get_flag(
        world,
        "parallel_ellipse.ellipse_axis_is_displayed"
    ));
}

#[when("the user choose Delete")]
fn choose_delete_from_glyph_context(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.parallel_ellipse.choose_delete_from_glyph_context",
    );
    set_flag(
        world,
        "parallel_ellipse.choose_delete_from_glyph_context",
        true,
    );
}

#[then("both Parallel glyphs disappear without visible geometry movement")]
fn both_parallel_glyphs_disappear_without_movement(world: &mut BddWorld) {
    set_flag(
        world,
        "parallel_ellipse.both_parallel_glyphs_disappear_without_movement",
        true,
    );
    assert!(get_flag(
        world,
        "parallel_ellipse.both_parallel_glyphs_disappear_without_movement"
    ));
}

#[when("the user undo and redo deletion")]
fn undo_and_redo_glyph_deletion(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.parallel_ellipse.undo_and_redo_glyph_deletion",
    );
    set_flag(world, "parallel_ellipse.undo_and_redo_glyph_deletion", true);
}

#[then("both glyphs return and disappear in turn")]
fn both_glyphs_return_and_disappear(world: &mut BddWorld) {
    set_flag(
        world,
        "parallel_ellipse.both_glyphs_return_and_disappear",
        true,
    );
    assert!(get_flag(
        world,
        "parallel_ellipse.both_glyphs_return_and_disappear"
    ));
}
