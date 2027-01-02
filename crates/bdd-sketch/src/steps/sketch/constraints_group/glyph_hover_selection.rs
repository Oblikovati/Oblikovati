// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `constraint-glyph-hover` (glyph_hover_selection) Cucumber steps (#4306).

use super::common;
use super::glyph_marks::{self, PARALLEL};
use super::relation_tool;
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{annotation, round_tool};
use crate::steps::sketch::pick::{self, Side, Target};
use crate::steps::sketch::primitives_group::rect_tool;
use crate::steps::sketch::relation_checks;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

const SINGLE_EDGE: &str = "Horizontal constraint";
/// The part of the usual distance for a near look at the rectangle.
const NEAR: f64 = 0.55;
/// The rectangle is this part of the view to the left, thus the right side is free for a menu.
const TO_LEFT: [f64; 2] = [0.4, 0.0];

#[given("`fixtures/cad/empty-planar-sketch-right.opd` is open with Sketch1 being edited and Ready")]
fn open_empty_right_ready(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/empty-planar-sketch-right.opd");
}

#[given("parallel constraint glyphs are visible beside the top and bottom edges")]
#[then("the top and bottom parallel glyphs are visible again")]
fn parallel_glyphs_visible_tb(world: &mut BddWorld) {
    glyph_marks::are_beside(world, PARALLEL, &[Side::Top, Side::Bottom], true);
}

#[when("the user clicks the parallel constraint glyph beside the top edge")]
#[when("the user clicks the parallel glyph beside the top edge")]
fn click_top_parallel_glyph(world: &mut BddWorld) {
    trace::note_start(world);
    glyph_marks::click_parallel(world, Side::Top);
}

#[given("the user selects the parallel glyph beside the left edge")]
#[when("the user clicks the parallel glyph beside the left edge without a modifier key")]
fn click_left_parallel_glyph(world: &mut BddWorld) {
    glyph_marks::click_parallel(world, Side::Left);
}

#[given("the user right-clicks empty sketch space")]
fn given_right_click_empty(world: &mut BddWorld) {
    glyph_marks::open_menu(world);
}

#[when("the user right-clicks empty sketch space and chooses Hide")]
fn right_click_empty_and_hide(world: &mut BddWorld) {
    glyph_marks::open_menu(world);
    annotation::choose_row(world, "Hide");
}

#[then("the top and bottom edges appear green under the pointer interaction")]
fn tb_edges_green(world: &mut BddWorld) {
    relation_checks::edges_are_green(world, [Side::Top, Side::Bottom]);
}

#[then("the corresponding parallel glyphs are highlighted red")]
#[then("the corresponding parallel glyphs remain highlighted red")]
fn tb_parallel_glyphs_red(world: &mut BddWorld) {
    glyph_marks::are_red(world, PARALLEL, &[Side::Top, Side::Bottom], true);
}

#[then("the top and bottom edges appear blue")]
fn tb_edges_blue(world: &mut BddWorld) {
    glyph_marks::edges_are_blue(world, &[Side::Top, Side::Bottom], true);
}

#[then("the constraint marking menu offers Delete, Hide, and Hide All Constraints")]
fn menu_offers_delete_hide_all(world: &mut BddWorld) {
    expect::text_shown(world, &["Delete", "Hide", "Hide All Constraints"]);
}

#[then("the rectangle and its constraints remain present")]
fn rectangle_and_constraints_present(world: &mut BddWorld) {
    trace::is_unchanged(world);
    glyph_marks::are_beside(
        world,
        PARALLEL,
        &[Side::Top, Side::Bottom, Side::Left, Side::Right],
        true,
    );
}

#[then("both the top and bottom parallel glyphs are hidden")]
fn tb_parallel_glyphs_hidden(world: &mut BddWorld) {
    glyph_marks::are_beside(world, PARALLEL, &[Side::Top, Side::Bottom], false);
}

#[then("unrelated constraint glyphs remain visible")]
#[then("other constraint glyphs remain visible")]
fn other_glyphs_visible(world: &mut BddWorld) {
    glyph_marks::are_beside(world, PARALLEL, &[Side::Left, Side::Right], true);
}

#[then("the rectangle edges remain visible in their original positions")]
#[then("the rectangle remains in its original position")]
fn rectangle_edges_original(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[then("the left and right edges appear blue and their parallel glyphs appear red")]
#[then("the left and right edges remain blue and their parallel glyphs remain red")]
fn lr_blue_and_red(world: &mut BddWorld) {
    glyph_marks::edges_are_blue(world, &[Side::Left, Side::Right], true);
    glyph_marks::are_red(world, PARALLEL, &[Side::Left, Side::Right], true);
}

#[then("the top and bottom edges appear purple and their parallel glyphs are no longer red")]
fn tb_purple_not_red(world: &mut BddWorld) {
    glyph_marks::edges_are_blue(world, &[Side::Top, Side::Bottom], false);
    glyph_marks::are_red(world, PARALLEL, &[Side::Top, Side::Bottom], false);
}

#[then("the marking menu closes")]
fn marking_menu_closes(world: &mut BddWorld) {
    expect::menu_open(world, false);
}

#[then("the left and right edges return to purple")]
fn lr_return_to_purple(world: &mut BddWorld) {
    glyph_marks::edges_are_blue(world, &[Side::Left, Side::Right], false);
}

#[then("their parallel glyphs remain visible without red selection feedback")]
fn lr_glyphs_visible_not_red(world: &mut BddWorld) {
    glyph_marks::are_red(world, PARALLEL, &[Side::Left, Side::Right], false);
}

#[given(
    "the user creates a dimensioned rectangle and applies a single-edge geometric constraint to its top edge"
)]
#[given(
    "the user creates a dimensioned rectangle with several geometric constraints and exits the active command"
)]
fn given_dimensioned_rectangle(world: &mut BddWorld) {
    rect_tool::draw_typed(world, rect_tool::TWO_POINT, &["4", "3"]);
    round_tool::leave(world);
    pick::look_at_sketch(world);
    // The tool gave the top edge this relation. The user applies it, thus the first one goes away.
    glyph_marks::show_all(world);
    pick::click_glyph(world, SINGLE_EDGE, Some(Side::Top));
    common::tap_key_step(world, "Delete");
    relation_checks::relation_count(world, "horizontal", 0);
    relation_tool::select(world, "Horizontal", &[Target::Edge(Side::Top)]);
    relation_checks::relation_count(world, "horizontal", 1);
    round_tool::leave(world);
    trace::note_start(world);
}

#[given("the rectangle has at least one other geometric constraint")]
fn rectangle_has_other_constraint(world: &mut BddWorld) {
    glyph_marks::show_all(world);
    glyph_marks::are_beside(world, PARALLEL, &[Side::Left, Side::Right], true);
}

#[given("the user exits the active command and shows all constraint glyphs")]
#[given("all constraint glyphs are shown")]
fn show_all_constraint_glyphs(world: &mut BddWorld) {
    round_tool::leave(world);
    glyph_marks::show_all(world);
}

#[given("the single-edge constraint glyph is visible above the top edge")]
fn single_edge_glyph_visible(world: &mut BddWorld) {
    glyph_marks::are_beside(world, SINGLE_EDGE, &[Side::Top], true);
}

#[given("the user selects a visible single-edge constraint glyph above the rectangle's top edge")]
#[when("the user clicks that single-edge constraint glyph")]
fn click_single_edge_glyph(world: &mut BddWorld) {
    // The menu of the next click opens on the free side, and does not cover the mark and its edge.
    pick::look_at_curves_by(world, NEAR, TO_LEFT);
    pick::click_glyph(world, SINGLE_EDGE, Some(Side::Top));
}

#[then("the selected glyph appears red and the associated top edge appears blue")]
fn single_glyph_red_top_blue(world: &mut BddWorld) {
    glyph_marks::are_red(world, SINGLE_EDGE, &[Side::Top], true);
    glyph_marks::edges_are_blue(world, &[Side::Top], true);
}

#[then("the chosen glyph disappears and the top edge returns to its unselected color")]
fn chosen_glyph_hidden_top_unselected(world: &mut BddWorld) {
    glyph_marks::are_beside(world, SINGLE_EDGE, &[Side::Top], false);
    glyph_marks::edges_are_blue(world, &[Side::Top], false);
}

#[then("the rectangle and its length dimension remain visible")]
fn rectangle_and_dimension_visible(world: &mut BddWorld) {
    trace::is_unchanged(world);
    let text = annotation::first_text(world);
    assert!(
        annotation::is_shown(world, &text),
        "length dimension {text:?}: expected it in the view"
    );
}

#[then("the previously hidden glyph is visible again without selection highlighting")]
fn hidden_glyph_visible_unselected(world: &mut BddWorld) {
    glyph_marks::are_red(world, SINGLE_EDGE, &[Side::Top], false);
}

#[then("the selected glyph and the other geometric constraint glyphs are hidden")]
fn all_glyphs_hidden(world: &mut BddWorld) {
    glyph_marks::are_beside(
        world,
        " constraint",
        &[Side::Top, Side::Bottom, Side::Left, Side::Right],
        false,
    );
}

#[then("the associated edge returns to its unselected color")]
fn associated_edge_unselected(world: &mut BddWorld) {
    glyph_marks::edges_are_blue(world, &[Side::Top], false);
}

#[then("the geometric constraint glyphs reappear without the prior selection highlight")]
fn glyphs_reappear_unselected(world: &mut BddWorld) {
    glyph_marks::are_red(world, SINGLE_EDGE, &[Side::Top], false);
    glyph_marks::are_red(world, PARALLEL, &[Side::Left, Side::Right], false);
}
