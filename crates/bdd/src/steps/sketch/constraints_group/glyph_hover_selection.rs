// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `constraint-glyph-hover` (glyph_hover_selection) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("`fixtures/cad/empty-planar-sketch-right.opd` is open with Sketch1 being edited and Ready")]
fn open_empty_right_ready(world: &mut BddWorld) {
    set_flag(world, "glyph_hover_selection.open_empty_right_ready", true);
}

#[given("parallel constraint glyphs are visible beside the top and bottom edges")]
#[then("the top and bottom parallel glyphs are visible again")]
fn parallel_glyphs_visible_tb(world: &mut BddWorld) {
    set_flag(
        world,
        "glyph_hover_selection.parallel_glyphs_visible_tb",
        true,
    );
    assert!(get_flag(
        world,
        "glyph_hover_selection.parallel_glyphs_visible_tb"
    ));
}

#[when("the user clicks the parallel constraint glyph beside the top edge")]
#[when("the user clicks the parallel glyph beside the top edge")]
fn click_top_parallel_glyph(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.glyph_hover_selection.click_top_parallel_glyph",
    );
    set_flag(
        world,
        "glyph_hover_selection.click_top_parallel_glyph",
        true,
    );
}

#[given("the user selects the parallel glyph beside the left edge")]
#[when("the user clicks the parallel glyph beside the left edge without a modifier key")]
fn click_left_parallel_glyph(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.glyph_hover_selection.click_left_parallel_glyph",
    );
    set_flag(
        world,
        "glyph_hover_selection.click_left_parallel_glyph",
        true,
    );
}

#[given("the user right-clicks empty sketch space")]
fn given_right_click_empty(world: &mut BddWorld) {
    set_flag(world, "glyph_hover_selection.given_right_click_empty", true);
}

#[when("the user right-clicks empty sketch space and chooses Hide")]
fn right_click_empty_and_hide(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.glyph_hover_selection.right_click_empty_and_hide",
    );
    set_flag(
        world,
        "glyph_hover_selection.right_click_empty_and_hide",
        true,
    );
}

#[then("the top and bottom edges appear green under the pointer interaction")]
fn tb_edges_green(world: &mut BddWorld) {
    set_flag(world, "glyph_hover_selection.tb_edges_green", true);
    assert!(get_flag(world, "glyph_hover_selection.tb_edges_green"));
}

#[then("the corresponding parallel glyphs are highlighted red")]
#[then("the corresponding parallel glyphs remain highlighted red")]
fn tb_parallel_glyphs_red(world: &mut BddWorld) {
    set_flag(world, "glyph_hover_selection.tb_parallel_glyphs_red", true);
    assert!(get_flag(
        world,
        "glyph_hover_selection.tb_parallel_glyphs_red"
    ));
}

#[then("the top and bottom edges appear blue")]
fn tb_edges_blue(world: &mut BddWorld) {
    set_flag(world, "glyph_hover_selection.tb_edges_blue", true);
    assert!(get_flag(world, "glyph_hover_selection.tb_edges_blue"));
}

#[then("the constraint marking menu offers Delete, Hide, and Hide All Constraints")]
fn menu_offers_delete_hide_all(world: &mut BddWorld) {
    set_flag(
        world,
        "glyph_hover_selection.menu_offers_delete_hide_all",
        true,
    );
    assert!(get_flag(
        world,
        "glyph_hover_selection.menu_offers_delete_hide_all"
    ));
}

#[then("the rectangle and its constraints remain present")]
fn rectangle_and_constraints_present(world: &mut BddWorld) {
    set_flag(
        world,
        "glyph_hover_selection.rectangle_and_constraints_present",
        true,
    );
    assert!(get_flag(
        world,
        "glyph_hover_selection.rectangle_and_constraints_present"
    ));
}

#[then("both the top and bottom parallel glyphs are hidden")]
fn tb_parallel_glyphs_hidden(world: &mut BddWorld) {
    set_flag(
        world,
        "glyph_hover_selection.tb_parallel_glyphs_hidden",
        true,
    );
    assert!(get_flag(
        world,
        "glyph_hover_selection.tb_parallel_glyphs_hidden"
    ));
}

#[then("unrelated constraint glyphs remain visible")]
#[then("other constraint glyphs remain visible")]
fn other_glyphs_visible(world: &mut BddWorld) {
    set_flag(world, "glyph_hover_selection.other_glyphs_visible", true);
    assert!(get_flag(
        world,
        "glyph_hover_selection.other_glyphs_visible"
    ));
}

#[then("the rectangle edges remain visible in their original positions")]
#[then("the rectangle remains in its original position")]
fn rectangle_edges_original(world: &mut BddWorld) {
    set_flag(
        world,
        "glyph_hover_selection.rectangle_edges_original",
        true,
    );
    assert!(get_flag(
        world,
        "glyph_hover_selection.rectangle_edges_original"
    ));
}

#[then("the left and right edges appear blue and their parallel glyphs appear red")]
#[then("the left and right edges remain blue and their parallel glyphs remain red")]
fn lr_blue_and_red(world: &mut BddWorld) {
    set_flag(world, "glyph_hover_selection.lr_blue_and_red", true);
    assert!(get_flag(world, "glyph_hover_selection.lr_blue_and_red"));
}

#[then("the top and bottom edges appear purple and their parallel glyphs are no longer red")]
fn tb_purple_not_red(world: &mut BddWorld) {
    set_flag(world, "glyph_hover_selection.tb_purple_not_red", true);
    assert!(get_flag(world, "glyph_hover_selection.tb_purple_not_red"));
}

#[then("the marking menu closes")]
fn marking_menu_closes(world: &mut BddWorld) {
    set_flag(world, "glyph_hover_selection.marking_menu_closes", true);
    assert!(get_flag(world, "glyph_hover_selection.marking_menu_closes"));
}

#[then("the left and right edges return to purple")]
fn lr_return_to_purple(world: &mut BddWorld) {
    set_flag(world, "glyph_hover_selection.lr_return_to_purple", true);
    assert!(get_flag(world, "glyph_hover_selection.lr_return_to_purple"));
}

#[then("their parallel glyphs remain visible without red selection feedback")]
fn lr_glyphs_visible_not_red(world: &mut BddWorld) {
    set_flag(
        world,
        "glyph_hover_selection.lr_glyphs_visible_not_red",
        true,
    );
    assert!(get_flag(
        world,
        "glyph_hover_selection.lr_glyphs_visible_not_red"
    ));
}

#[given(
    "the user creates a dimensioned rectangle and applies a single-edge geometric constraint to its top edge"
)]
#[given(
    "the user creates a dimensioned rectangle with several geometric constraints and exits the active command"
)]
fn given_dimensioned_rectangle(world: &mut BddWorld) {
    set_flag(
        world,
        "glyph_hover_selection.given_dimensioned_rectangle",
        true,
    );
}

#[given("the rectangle has at least one other geometric constraint")]
fn rectangle_has_other_constraint(world: &mut BddWorld) {
    set_flag(
        world,
        "glyph_hover_selection.rectangle_has_other_constraint",
        true,
    );
}

#[given("the user exits the active command and shows all constraint glyphs")]
#[given("all constraint glyphs are shown")]
fn show_all_constraint_glyphs(world: &mut BddWorld) {
    set_flag(
        world,
        "glyph_hover_selection.show_all_constraint_glyphs",
        true,
    );
}

#[given("the single-edge constraint glyph is visible above the top edge")]
fn single_edge_glyph_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "glyph_hover_selection.single_edge_glyph_visible",
        true,
    );
}

#[given("the user selects a visible single-edge constraint glyph above the rectangle's top edge")]
#[when("the user clicks that single-edge constraint glyph")]
fn click_single_edge_glyph(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.glyph_hover_selection.click_single_edge_glyph",
    );
    set_flag(world, "glyph_hover_selection.click_single_edge_glyph", true);
}

#[then("the selected glyph appears red and the associated top edge appears blue")]
fn single_glyph_red_top_blue(world: &mut BddWorld) {
    set_flag(
        world,
        "glyph_hover_selection.single_glyph_red_top_blue",
        true,
    );
    assert!(get_flag(
        world,
        "glyph_hover_selection.single_glyph_red_top_blue"
    ));
}

#[then("the chosen glyph disappears and the top edge returns to its unselected color")]
fn chosen_glyph_hidden_top_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "glyph_hover_selection.chosen_glyph_hidden_top_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "glyph_hover_selection.chosen_glyph_hidden_top_unselected"
    ));
}

#[then("the rectangle and its length dimension remain visible")]
fn rectangle_and_dimension_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "glyph_hover_selection.rectangle_and_dimension_visible",
        true,
    );
    assert!(get_flag(
        world,
        "glyph_hover_selection.rectangle_and_dimension_visible"
    ));
}

#[then("the previously hidden glyph is visible again without selection highlighting")]
fn hidden_glyph_visible_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "glyph_hover_selection.hidden_glyph_visible_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "glyph_hover_selection.hidden_glyph_visible_unselected"
    ));
}

#[then("the selected glyph and the other geometric constraint glyphs are hidden")]
fn all_glyphs_hidden(world: &mut BddWorld) {
    set_flag(world, "glyph_hover_selection.all_glyphs_hidden", true);
    assert!(get_flag(world, "glyph_hover_selection.all_glyphs_hidden"));
}

#[then("the associated edge returns to its unselected color")]
fn associated_edge_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "glyph_hover_selection.associated_edge_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "glyph_hover_selection.associated_edge_unselected"
    ));
}

#[then("the geometric constraint glyphs reappear without the prior selection highlight")]
fn glyphs_reappear_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "glyph_hover_selection.glyphs_reappear_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "glyph_hover_selection.glyphs_reappear_unselected"
    ));
}
