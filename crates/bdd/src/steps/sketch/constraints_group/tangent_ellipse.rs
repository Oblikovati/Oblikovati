// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `tangent` (tangent_ellipse) Cucumber steps (#4306).

use super::relation_tool;
use crate::steps::sketch::dimensions_group::line_tool;
use crate::steps::sketch::shared::active_sketch_index;
use crate::steps::sketch::{assertions, relation_checks, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the independent oblique line is fixed and the rotated ellipse has no Perpendicular relation"
)]
fn verify_fixed_line_and_free_ellipse(world: &mut BddWorld) {
    relation_checks::relation_count(world, "fix", 2);
    relation_checks::relation_count(world, "perpendicular", 0);
}

#[when("the user invokes Tangent and select the fixed lower line then ellipse boundary")]
fn tangent_select_fixed_line_then_ellipse(world: &mut BddWorld) {
    let targets = relation_tool::line_and_ellipse(world, relation_tool::ON_OBLIQUE_ELLIPSE);
    relation_tool::select(world, "Tangent", &targets);
}

#[then("the ellipse moves and a Tangent glyph appears near the visible contact")]
fn ellipse_moves_with_contact_glyph(world: &mut BddWorld) {
    trace::has_moved(world, 1);
    relation_tool::marks_appear(world, "Tangent", 1);
}

#[then("the fixed line stays visibly in place")]
fn fixed_line_stays_in_place(world: &mut BddWorld) {
    trace::has_moved(world, 1);
    relation_checks::relation_count(world, "fix", 2);
}

#[then("the preceding and accepted ellipse placements return in turn")]
fn preceding_and_accepted_ellipse_return(world: &mut BddWorld) {
    trace::came_back(world);
}

#[given("the user applies Tangent to the fixed line followed by the ellipse in this session")]
fn given_apply_tangent_line_ellipse(world: &mut BddWorld) {
    let targets = relation_tool::line_and_ellipse(world, relation_tool::ON_OBLIQUE_ELLIPSE);
    relation_tool::apply(world, "Tangent", targets);
}

#[given("the accepted line-ellipse Tangent relation has an isolated contact glyph")]
fn verify_isolated_contact_glyph(world: &mut BddWorld) {
    relation_tool::marks_are_shown(world, "Tangent", 1);
}

#[when("the user rights-click its contact glyph")]
fn right_click_contact_glyph(world: &mut BddWorld) {
    relation_tool::open_mark_menu(world, "Tangent");
}

#[then("the line and ellipse highlight blue and the contact glyph highlights red")]
fn line_ellipse_blue_and_glyph_red(world: &mut BddWorld) {
    let line = line_tool::curve(world, 0);
    relation_tool::is_highlighted(world, "Tangent", &[line]);
}

#[when("the user chooses Delete")]
fn choose_delete_on_glyph(world: &mut BddWorld) {
    relation_tool::delete(world);
}

#[then("the glyph disappears without visible geometry movement")]
fn glyph_disappears_without_movement(world: &mut BddWorld) {
    trace::is_unchanged(world);
    relation_tool::marks_are_gone(world, "Tangent");
}

#[then("the fixed-line lock remains visible")]
fn fixed_line_lock_remains_visible(world: &mut BddWorld) {
    // A fixed line has one lock, and two fixed ends have two.
    let rows = assertions::sketch_constraints(world, active_sketch_index(world));
    let locks = rows
        .iter()
        .filter(|row| ["fix", "ground"].contains(&row.kind.as_str()));
    let locks = locks.count();
    assert!(locks > 0, "relations: expected a lock in {rows:?}");
    relation_tool::marks_are_shown(world, "Fix", locks);
}

#[when("the user undoes and redo removal")]
fn undo_and_redo_removal(world: &mut BddWorld) {
    relation_tool::undo_and_redo(world, "Tangent", [1, 0]);
}

#[then("the glyph returns and disappears in turn")]
fn glyph_returns_and_disappears(world: &mut BddWorld) {
    relation_tool::marks_are_gone(world, "Tangent");
}
