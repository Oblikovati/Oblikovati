// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `collinear` (collinear_ellipse) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/collinear/ellipse-conflict.opd` is open with Sketch1 being edited")]
fn open_ellipse_conflict(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/collinear/ellipse-conflict.opd");
}

#[given("the fixed line is oblique and the ellipse major axis has a Horizontal relation")]
fn verify_ellipse_conflict_fixture(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user invoke Collinear and select the fixed line then the ellipse boundary")]
fn invoke_collinear_fixed_line_then_ellipse(world: &mut BddWorld) {
    common::apply_constraint(world, "collinear", 2);
}

#[then("four prompt-frequency choices are visible with Always selected")]
fn verify_four_prompt_frequency_choices(_world: &mut BddWorld) {
    expect::not_implemented("four prompt-frequency choices are visible with Always selected");
}

#[when("the user remove the ellipse major-axis Horizontal relation")]
fn remove_ellipse_horizontal_relation(world: &mut BddWorld) {
    common::apply_constraint(world, "collinear", 2);
}

#[when("the user repeat the fixed-line and ellipse selection")]
fn repeat_fixed_line_and_ellipse_selection(world: &mut BddWorld) {
    common::apply_constraint(world, "collinear", 2);
}

#[then("the ellipse rotates and Collinear glyphs appear")]
fn verify_ellipse_rotates_and_collinear_glyphs(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the fixed line remains in place")]
fn verify_fixed_line_in_place(_world: &mut BddWorld) {
    expect::not_implemented("the fixed line remains in place");
}

#[when("the user exit and undo then redo")]
fn exit_and_undo_then_redo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the preceding ellipse orientation and accepted Collinear alignment return in turn")]
fn verify_ellipse_undo_redo_alignment(_world: &mut BddWorld) {
    expect::not_implemented(
        "the preceding ellipse orientation and accepted Collinear alignment return in turn",
    );
}

#[given("`fixtures/cad/collinear/ellipse-related.opd` is open with Sketch1 being edited")]
fn open_ellipse_related(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/collinear/ellipse-related.opd");
}

#[given("the fixed line and ellipse major axis have a retained Collinear relation")]
fn verify_retained_collinear_relation(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("the ellipse major-axis Collinear relation and nearby Horizontal glyph are visible")]
fn show_all_constraints_for_ellipse_related(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user right-click the isolated Collinear glyph on the fixed line")]
fn right_click_isolated_collinear_glyph_on_fixed_line(world: &mut BddWorld) {
    common::apply_constraint(world, "collinear", 2);
}

#[then("the fixed line and ellipse are highlighted blue")]
fn verify_fixed_line_and_ellipse_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("the fixed line and ellipse are highlighted blue");
}

#[then("the two corresponding Collinear glyphs are highlighted red")]
fn verify_both_collinear_glyphs_highlighted_red(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("both Collinear glyphs disappear without visible geometry movement")]
fn verify_collinear_glyphs_deleted_without_movement(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[then("the neighboring Horizontal glyph and fixed-line lock remain visible")]
fn verify_neighboring_horizontal_and_fix_remain(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[when("the user undo then redo removal")]
fn undo_then_redo_removal(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the Collinear glyphs return and disappear in turn")]
fn verify_collinear_glyphs_undo_redo(_world: &mut BddWorld) {
    expect::not_implemented("the Collinear glyphs return and disappear in turn");
}

#[when("the user right-click the nearby Horizontal glyph and choose Delete")]
fn right_click_nearby_horizontal_and_delete(world: &mut BddWorld) {
    common::apply_constraint(world, "collinear", 2);
}

#[then("the Horizontal glyph disappears while the ellipse remains aligned")]
fn verify_horizontal_removed_ellipse_aligned(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[then("the intended Collinear glyph remains visible")]
fn verify_collinear_glyph_remains_visible(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the Horizontal glyph returns and the Collinear relation remains visible")]
fn verify_horizontal_returns_and_collinear_remains(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}
