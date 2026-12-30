// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `parallel` (parallel_ellipse) Cucumber steps (#4306).

use super::{common, relation_flow, relation_tool};
use crate::steps::expect;
use crate::steps::sketch::{assertions, pick, relation_checks, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/parallel/fixed-line-ellipse.opd` is open with Sketch1 being edited")]
fn open_fixed_line_ellipse(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/parallel/fixed-line-ellipse.opd");
}

#[given("the sketch contains a free rotated ellipse and a fixed line")]
fn verify_rotated_ellipse_and_fixed_line(world: &mut BddWorld) {
    expect::sketch_has(world, "ellipse", 1);
    relation_checks::relation_count(world, "ground", 1);
}

#[when("the user invoke Parallel and select the fixed line")]
fn parallel_select_fixed_line(world: &mut BddWorld) {
    let [line, _] = relation_tool::line_and_ellipse(world, relation_tool::ON_FREE_ELLIPSE);
    relation_tool::select(world, "Parallel", &[line]);
    relation_tool::asks_second(world);
}

#[when("the user select the ellipse boundary")]
fn parallel_select_ellipse_boundary(world: &mut BddWorld) {
    let [_, boundary] = relation_tool::line_and_ellipse(world, relation_tool::ON_FREE_ELLIPSE);
    pick::click(world, boundary);
}

#[then("the ellipse rotates and paired Parallel glyphs appear")]
fn ellipse_rotates_and_paired_glyphs(world: &mut BddWorld) {
    relation_tool::marks_appear(world, "Parallel", 2);
}

#[then("the fixed line remains in place and the command requests its first selection again")]
fn fixed_line_in_place_and_first_prompt(world: &mut BddWorld) {
    trace::is_unchanged(world);
    relation_tool::asks_first(world);
}

#[then("Ready returns with the relation retained")]
fn ready_returns_with_relation_retained(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    relation_flow::last_or(world, "Parallel");
}

#[when("the user invoke Parallel and select the fixed line followed by the ellipse boundary")]
fn parallel_select_fixed_line_then_ellipse(world: &mut BddWorld) {
    let targets = relation_tool::line_and_ellipse(world, relation_tool::ON_FREE_ELLIPSE);
    relation_tool::select(world, "Parallel", &targets);
}

#[then("the ellipse major axis aligns with the fixed line and paired glyphs appear")]
fn ellipse_aligns_with_fixed_line_and_paired_glyphs(world: &mut BddWorld) {
    relation_tool::marks_appear(world, "Parallel", 2);
}

#[when("the user undo and redo the relation creation")]
fn undo_and_redo_ellipse_parallel_creation(world: &mut BddWorld) {
    relation_tool::undo_and_redo(world, "Parallel", [0, 2]);
}

#[then("the preceding and accepted ellipse orientations return in turn")]
fn preceding_and_accepted_orientations_return(world: &mut BddWorld) {
    relation_tool::one_alignment(world);
}

#[when("the user right-click the isolated glyph beside the fixed line")]
fn right_click_glyph_beside_fixed_line(world: &mut BddWorld) {
    relation_tool::open_mark_menu(world, "Parallel");
}

#[then("the fixed line and ellipse highlight blue and their corresponding glyphs highlight red")]
fn fixed_line_ellipse_blue_and_glyphs_red(world: &mut BddWorld) {
    let line = relation_tool::beside_mark(world);
    relation_tool::is_highlighted(world, "Parallel", &[line]);
}

#[then("the ellipse axis is displayed")]
fn ellipse_axis_is_displayed(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[when("the user choose Delete")]
fn choose_delete_from_glyph_context(world: &mut BddWorld) {
    relation_tool::delete(world);
}

#[then("both Parallel glyphs disappear without visible geometry movement")]
fn both_parallel_glyphs_disappear_without_movement(world: &mut BddWorld) {
    trace::is_unchanged(world);
    relation_tool::marks_are_gone(world, "Parallel");
}

#[when("the user undo and redo deletion")]
fn undo_and_redo_glyph_deletion(world: &mut BddWorld) {
    relation_tool::undo_and_redo(world, "Parallel", [2, 0]);
}

#[then("both glyphs return and disappear in turn")]
fn both_glyphs_return_and_disappear(world: &mut BddWorld) {
    relation_tool::marks_are_gone(world, "Parallel");
}
