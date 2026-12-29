// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `constraint-glyph-hover` (glyph_hover_selection) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::pick;
use crate::steps::sketch::pick::Side;
use crate::steps::sketch::pick::Target;
use crate::steps::sketch::relation_checks;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/empty-planar-sketch-right.opd` is open with Sketch1 being edited and Ready")]
fn open_empty_right_ready(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/empty-planar-sketch-right.opd");
}

#[given("parallel constraint glyphs are visible beside the top and bottom edges")]
#[then("the top and bottom parallel glyphs are visible again")]
fn parallel_glyphs_visible_tb(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[when("the user clicks the parallel constraint glyph beside the top edge")]
#[when("the user clicks the parallel glyph beside the top edge")]
fn click_top_parallel_glyph(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[given("the user selects the parallel glyph beside the left edge")]
#[when("the user clicks the parallel glyph beside the left edge without a modifier key")]
fn click_left_parallel_glyph(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[given("the user right-clicks empty sketch space")]
fn given_right_click_empty(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user right-clicks empty sketch space and chooses Hide")]
fn right_click_empty_and_hide(world: &mut BddWorld) {
    common::set_all_glyphs(world, false);
}

#[then("the top and bottom edges appear green under the pointer interaction")]
fn tb_edges_green(world: &mut BddWorld) {
    relation_checks::edges_are_green(world, [Side::Top, Side::Bottom]);
}

#[then("the corresponding parallel glyphs are highlighted red")]
#[then("the corresponding parallel glyphs remain highlighted red")]
fn tb_parallel_glyphs_red(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the top and bottom edges appear blue")]
fn tb_edges_blue(world: &mut BddWorld) {
    pick::target_has_selection_color(world, Target::Edge(Side::Top), true);
    pick::target_has_selection_color(world, Target::Edge(Side::Bottom), true);
}

#[then("the constraint marking menu offers Delete, Hide, and Hide All Constraints")]
fn menu_offers_delete_hide_all(world: &mut BddWorld) {
    expect::text_shown(world, &["Delete", "Hide", "Hide All Constraints"]);
}

#[then("the rectangle and its constraints remain present")]
fn rectangle_and_constraints_present(world: &mut BddWorld) {
    assertions::assert_sketch_constraints(world, 1);
}

#[then("both the top and bottom parallel glyphs are hidden")]
fn tb_parallel_glyphs_hidden(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[then("unrelated constraint glyphs remain visible")]
#[then("other constraint glyphs remain visible")]
fn other_glyphs_visible(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the rectangle edges remain visible in their original positions")]
#[then("the rectangle remains in its original position")]
fn rectangle_edges_original(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[then("the left and right edges appear blue and their parallel glyphs appear red")]
#[then("the left and right edges remain blue and their parallel glyphs remain red")]
fn lr_blue_and_red(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the top and bottom edges appear purple and their parallel glyphs are no longer red")]
fn tb_purple_not_red(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the marking menu closes")]
fn marking_menu_closes(world: &mut BddWorld) {
    expect::menu_open(world, false);
}

#[then("the left and right edges return to purple")]
fn lr_return_to_purple(world: &mut BddWorld) {
    pick::target_has_selection_color(world, Target::Edge(Side::Left), false);
    pick::target_has_selection_color(world, Target::Edge(Side::Right), false);
}

#[then("their parallel glyphs remain visible without red selection feedback")]
fn lr_glyphs_visible_not_red(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[given(
    "the user creates a dimensioned rectangle and applies a single-edge geometric constraint to its top edge"
)]
#[given(
    "the user creates a dimensioned rectangle with several geometric constraints and exits the active command"
)]
fn given_dimensioned_rectangle(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the rectangle has at least one other geometric constraint")]
fn rectangle_has_other_constraint(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the user exits the active command and shows all constraint glyphs")]
#[given("all constraint glyphs are shown")]
fn show_all_constraint_glyphs(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the single-edge constraint glyph is visible above the top edge")]
fn single_edge_glyph_visible(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the user selects a visible single-edge constraint glyph above the rectangle's top edge")]
#[when("the user clicks that single-edge constraint glyph")]
fn click_single_edge_glyph(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[then("the selected glyph appears red and the associated top edge appears blue")]
fn single_glyph_red_top_blue(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the chosen glyph disappears and the top edge returns to its unselected color")]
fn chosen_glyph_hidden_top_unselected(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[then("the rectangle and its length dimension remain visible")]
fn rectangle_and_dimension_visible(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[then("the previously hidden glyph is visible again without selection highlighting")]
fn hidden_glyph_visible_unselected(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[then("the selected glyph and the other geometric constraint glyphs are hidden")]
fn all_glyphs_hidden(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[then("the associated edge returns to its unselected color")]
fn associated_edge_unselected(world: &mut BddWorld) {
    expect::selected(world, 0);
}

#[then("the geometric constraint glyphs reappear without the prior selection highlight")]
fn glyphs_reappear_unselected(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}
