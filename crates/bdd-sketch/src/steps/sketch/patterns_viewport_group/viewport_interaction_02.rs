// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 2) (#4306).

use super::ops;
use super::viewport_checks as view;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::pick::{self, Side, Target};
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user right-clicks the top edge's parallel constraint glyph")]
#[when("the user right-clicks the restored top parallel glyph")]
fn right_click_top_parallel_glyph(world: &mut BddWorld) {
    pick::look_above_menu(world);
    pick::right_click_glyph(world, "Parallel constraint", Some(Side::Top));
}

#[when("the user presses Escape to dismiss the relation menu")]
fn escape_dismiss_relation_menu(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then(
    "the rectangle edges return to their unselected color and the relation glyphs lose their red highlight"
)]
fn rect_edges_unselected_glyphs_not_red(world: &mut BddWorld) {
    view::rectangle_is_free(world);
    view::marks_are(world, view::PARALLEL, false);
}

#[when("the user right-clicks the top edge's parallel constraint glyph and chooses Hide")]
#[when("the user right-clicks the top parallel glyph and chooses Hide")]
#[when("the user hides the parallel relation from its marking menu")]
fn hide_top_parallel_from_menu(world: &mut BddWorld) {
    pick::hide_glyph(world, "Parallel constraint", Side::Top);
}

#[then("both glyphs for that parallel relation disappear")]
fn parallel_glyphs_disappear(world: &mut BddWorld) {
    view::parallel_marks_are(world, 2);
}

#[then("the other visible geometric constraint glyphs and the length dimension remain visible")]
fn other_glyphs_and_dim_visible(world: &mut BddWorld) {
    expect::text_shown(world, &[view::HORIZONTAL]);
    assertions::assert_sketch_dimensions(world, 1);
}

#[then("the parallel relation glyphs reappear along with the other constraint glyphs")]
fn parallel_glyphs_reappear(world: &mut BddWorld) {
    expect::constraint_glyphs(world, true);
    expect::text_shown(world, &[view::PARALLEL, view::HORIZONTAL]);
}

#[then("both parallel glyphs disappear and the other top-edge constraint glyph remains visible")]
fn parallel_gone_other_top_visible(world: &mut BddWorld) {
    view::parallel_marks_are(world, 2);
    expect::text_shown(world, &[view::HORIZONTAL]);
}

#[when("the user clicks the remaining top-edge glyph and right-clicks empty viewport space")]
fn click_remaining_top_glyph_and_menu(world: &mut BddWorld) {
    pick::click_other_top_glyph(world);
    view::right_click(world, Target::Empty);
}

#[then("the top edge is highlighted blue and that glyph is highlighted red")]
fn top_edge_blue_other_glyph_red(world: &mut BddWorld) {
    view::marks_are(world, view::HORIZONTAL, true);
    view::selected(world, Target::Edge(Side::Top));
}

#[then("the bottom edge remains in its unselected color")]
fn bottom_edge_unselected(world: &mut BddWorld) {
    view::free(world, Target::Edge(Side::Bottom));
}

#[then("the context list offers Show All Constraints")]
fn context_list_offers_show_all_constraints(world: &mut BddWorld) {
    expect::text_shown(world, &["Show All Constraints"]);
}

#[given("the lower parallel glyph is separated from other visible glyphs")]
fn lower_parallel_glyph_present(world: &mut BddWorld) {
    view::show_marks(world, true);
}

#[when("the user clicks the former location of its lower glyph")]
fn click_former_lower_glyph_location(world: &mut BddWorld) {
    pick::click_former_lower_glyph(world);
}

#[then("the rectangle edges are in their unselected color")]
fn rect_edges_unselected_check(world: &mut BddWorld) {
    expect::selected(world, 0);
    view::rectangle_is_free(world);
}

#[then("no relation glyph is highlighted")]
fn no_relation_glyph_highlighted(world: &mut BddWorld) {
    view::parallel_marks_are(world, 2);
    view::marks_are(world, view::PARALLEL, false);
    view::marks_are(world, view::HORIZONTAL, false);
}

#[given("the user clicks a visible glyph for that Parallel relation")]
#[given("the Parallel relation between the vertical sides is selected")]
fn select_vertical_parallel_relation(world: &mut BddWorld) {
    pick::click_glyph(world, view::PARALLEL, Some(Side::Left));
}

#[given("the pointer remains over that glyph and the relation is selected")]
fn pointer_stays_over_vertical_glyph(world: &mut BddWorld) {
    expect::selected(world, 1);
    view::marks_are(world, view::PARALLEL, true);
}

#[when("the user presses Escape without moving the pointer")]
fn press_escape_keep_pointer(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the hovered glyph and associated rectangle sides retain their hover highlighting")]
fn hovered_glyph_retains_hover(world: &mut BddWorld) {
    expect::text_shown(world, &[view::PARALLEL]);
    pick::target_is_green(world, Target::Edge(Side::Left));
    pick::target_is_green(world, Target::Edge(Side::Right));
}

#[then("the Parallel relation and rectangle geometry remain in place")]
#[then("the rectangle and both Parallel relations remain in place")]
fn parallel_and_rect_in_place(world: &mut BddWorld) {
    expect::text_shown(world, &["Parallel constraint"]);
    trace::is_unchanged(world);
}

#[when("the user clicks the Parallel glyph beside the bottom horizontal side without a modifier")]
fn click_bottom_parallel_glyph(world: &mut BddWorld) {
    pick::click_glyph(world, "Parallel constraint", Some(Side::Bottom));
}

#[when("the user right-clicks the Parallel glyph beside a horizontal side")]
fn right_click_horizontal_parallel_glyph(world: &mut BddWorld) {
    pick::look_above_menu(world);
    pick::right_click_glyph(world, "Parallel constraint", Some(Side::Bottom));
}

#[then("the current selection contains only the Parallel relation between the horizontal sides")]
fn horizontal_parallel_only_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    view::sides(world, view::LEVEL, true);
}

#[then("the same horizontal-side relation remains selected")]
fn horizontal_parallel_only_selected_2(world: &mut BddWorld) {
    expect::selected(world, 1);
    view::sides(world, view::LEVEL, true);
}

#[then("the menu closes and the horizontal-side relation remains selected")]
fn horizontal_parallel_only_selected_3(world: &mut BddWorld) {
    expect::menu_open(world, false);
    expect::selected(world, 1);
}
