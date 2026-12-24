// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 2) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user right-clicks the top edge's parallel constraint glyph")]
#[when("the user right-clicks the restored top parallel glyph")]
fn right_click_top_parallel_glyph(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user presses Escape to dismiss the relation menu")]
fn escape_dismiss_relation_menu(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then(
    "the rectangle edges return to their unselected color and the relation glyphs lose their red highlight"
)]
fn rect_edges_unselected_glyphs_not_red(_world: &mut BddWorld) {
    expect::not_implemented(
        "the rectangle edges return to their unselected color and the relation glyphs lose their red highlight",
    );
}

#[when("the user right-clicks the top edge's parallel constraint glyph and chooses Hide")]
#[when("the user right-clicks the top parallel glyph and chooses Hide")]
#[when("the user hides the parallel relation from its marking menu")]
fn hide_top_parallel_from_menu(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("both glyphs for that parallel relation disappear")]
fn parallel_glyphs_disappear(_world: &mut BddWorld) {
    expect::not_implemented("both glyphs for that parallel relation disappear");
}

#[then("the other visible geometric constraint glyphs and the length dimension remain visible")]
fn other_glyphs_and_dim_visible(_world: &mut BddWorld) {
    expect::not_implemented(
        "the other visible geometric constraint glyphs and the length dimension remain visible",
    );
}

#[then("the parallel relation glyphs reappear along with the other constraint glyphs")]
fn parallel_glyphs_reappear(_world: &mut BddWorld) {
    expect::not_implemented(
        "the parallel relation glyphs reappear along with the other constraint glyphs",
    );
}

#[then("both parallel glyphs disappear and the other top-edge constraint glyph remains visible")]
fn parallel_gone_other_top_visible(_world: &mut BddWorld) {
    expect::not_implemented(
        "both parallel glyphs disappear and the other top-edge constraint glyph remains visible",
    );
}

#[when("the user clicks the remaining top-edge glyph and right-clicks empty viewport space")]
fn click_remaining_top_glyph_and_menu(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the top edge is highlighted blue and that glyph is highlighted red")]
fn top_edge_blue_other_glyph_red(_world: &mut BddWorld) {
    expect::not_implemented("the top edge is highlighted blue and that glyph is highlighted red");
}

#[then("the bottom edge remains in its unselected color")]
fn bottom_edge_unselected(_world: &mut BddWorld) {
    expect::not_implemented("the bottom edge remains in its unselected color");
}

#[then("the context list offers Show All Constraints")]
fn context_list_offers_show_all_constraints(world: &mut BddWorld) {
    expect::text_shown(world, &["Show All Constraints"]);
}

#[given("the lower parallel glyph is separated from other visible glyphs")]
fn lower_parallel_glyph_present(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user clicks the former location of its lower glyph")]
fn click_former_lower_glyph_location(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the rectangle edges are in their unselected color")]
fn rect_edges_unselected_check(_world: &mut BddWorld) {
    expect::not_implemented("the rectangle edges are in their unselected color");
}

#[then("no relation glyph is highlighted")]
fn no_relation_glyph_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("no relation glyph is highlighted");
}

#[given("the user clicks a visible glyph for that Parallel relation")]
#[given("the Parallel relation between the vertical sides is selected")]
fn select_vertical_parallel_relation(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the pointer remains over that glyph and the relation is selected")]
fn pointer_stays_over_vertical_glyph(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user presses Escape without moving the pointer")]
fn press_escape_keep_pointer(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the hovered glyph and associated rectangle sides retain their hover highlighting")]
fn hovered_glyph_retains_hover(_world: &mut BddWorld) {
    expect::not_implemented(
        "the hovered glyph and associated rectangle sides retain their hover highlighting",
    );
}

#[then("the Parallel relation and rectangle geometry remain in place")]
#[then("the rectangle and both Parallel relations remain in place")]
fn parallel_and_rect_in_place(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user clicks the Parallel glyph beside the bottom horizontal side without a modifier")]
fn click_bottom_parallel_glyph(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user right-clicks the Parallel glyph beside a horizontal side")]
fn right_click_horizontal_parallel_glyph(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the current selection contains only the Parallel relation between the horizontal sides")]
fn horizontal_parallel_only_selected(_world: &mut BddWorld) {
    expect::not_implemented(
        "the current selection contains only the Parallel relation between the horizontal sides",
    );
}

#[then("the same horizontal-side relation remains selected")]
fn horizontal_parallel_only_selected_2(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("the menu closes and the horizontal-side relation remains selected")]
fn horizontal_parallel_only_selected_3(world: &mut BddWorld) {
    expect::menu_open(world, false);
    expect::selected(world, 1);
}
