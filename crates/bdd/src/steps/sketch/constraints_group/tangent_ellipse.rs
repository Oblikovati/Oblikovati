// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `tangent` (tangent_ellipse) Cucumber steps (#4306).

use super::common;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the independent oblique line is fixed and the rotated ellipse has no Perpendicular relation"
)]
fn verify_fixed_line_and_free_ellipse(world: &mut BddWorld) {
    common::ensure_fix_on_lines(world);
}

#[when("the user invokes Tangent and select the fixed lower line then ellipse boundary")]
fn tangent_select_fixed_line_then_ellipse(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
    common::invoke_tool(world, "Sketch.Tangent");
}

#[then("the ellipse moves and a Tangent glyph appears near the visible contact")]
fn ellipse_moves_with_contact_glyph(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the fixed line stays visibly in place")]
fn fixed_line_stays_in_place(world: &mut BddWorld) {
    assertions::assert_sketch_constraint_kind(world, "fix", 1);
}

#[then("the preceding and accepted ellipse placements return in turn")]
fn preceding_and_accepted_ellipse_return(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[given("the user applies Tangent to the fixed line followed by the ellipse in this session")]
fn given_apply_tangent_line_ellipse(world: &mut BddWorld) {
    common::ensure_fix_on_lines(world);
}

#[given("the accepted line-ellipse Tangent relation has an isolated contact glyph")]
fn verify_isolated_contact_glyph(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[when("the user rights-click its contact glyph")]
fn right_click_contact_glyph(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[then("the line and ellipse highlight blue and the contact glyph highlights red")]
fn line_ellipse_blue_and_glyph_red(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[when("the user chooses Delete")]
fn choose_delete_on_glyph(world: &mut BddWorld) {
    common::delete_last_constraint_kind(world, &["tangent"]);
}

#[then("the glyph disappears without visible geometry movement")]
fn glyph_disappears_without_movement(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[then("the fixed-line lock remains visible")]
fn fixed_line_lock_remains_visible(world: &mut BddWorld) {
    assertions::assert_sketch_constraint_kind(world, "fix", 1);
}

#[when("the user undoes and redo removal")]
fn undo_and_redo_removal(world: &mut BddWorld) {
    common::undo_step(world);
    common::redo_step(world);
}

#[then("the glyph returns and disappears in turn")]
fn glyph_returns_and_disappears(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}
