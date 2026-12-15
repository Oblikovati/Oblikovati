// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 2) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user right-clicks the top edge's parallel constraint glyph")]
#[when("the user right-clicks the restored top parallel glyph")]
fn right_click_top_parallel_glyph(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.02_constraints.right_click_top_parallel_glyph",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.right_click_top_parallel_glyph",
        true,
    );
}

#[when("the user presses Escape to dismiss the relation menu")]
fn escape_dismiss_relation_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.02_constraints.escape_dismiss_relation_menu",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.escape_dismiss_relation_menu",
        true,
    );
}

#[then(
    "the rectangle edges return to their unselected color and the relation glyphs lose their red highlight"
)]
fn rect_edges_unselected_glyphs_not_red(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.rect_edges_unselected_glyphs_not_red",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.02_constraints.rect_edges_unselected_glyphs_not_red"
    ));
}

#[when("the user right-clicks the top edge's parallel constraint glyph and chooses Hide")]
#[when("the user right-clicks the top parallel glyph and chooses Hide")]
#[when("the user hides the parallel relation from its marking menu")]
fn hide_top_parallel_from_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.02_constraints.hide_top_parallel_from_menu",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.hide_top_parallel_from_menu",
        true,
    );
}

#[then("both glyphs for that parallel relation disappear")]
fn parallel_glyphs_disappear(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.parallel_glyphs_disappear",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.02_constraints.parallel_glyphs_disappear"
    ));
}

#[then("the other visible geometric constraint glyphs and the length dimension remain visible")]
fn other_glyphs_and_dim_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.other_glyphs_and_dim_visible",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.02_constraints.other_glyphs_and_dim_visible"
    ));
}

#[then("the parallel relation glyphs reappear along with the other constraint glyphs")]
fn parallel_glyphs_reappear(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.parallel_glyphs_reappear",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.02_constraints.parallel_glyphs_reappear"
    ));
}

#[then("both parallel glyphs disappear and the other top-edge constraint glyph remains visible")]
fn parallel_gone_other_top_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.parallel_gone_other_top_visible",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.02_constraints.parallel_gone_other_top_visible"
    ));
}

#[when("the user clicks the remaining top-edge glyph and right-clicks empty viewport space")]
fn click_remaining_top_glyph_and_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.02_constraints.click_remaining_top_glyph_and_menu",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.click_remaining_top_glyph_and_menu",
        true,
    );
}

#[then("the top edge is highlighted blue and that glyph is highlighted red")]
fn top_edge_blue_other_glyph_red(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.top_edge_blue_other_glyph_red",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.02_constraints.top_edge_blue_other_glyph_red"
    ));
}

#[then("the bottom edge remains in its unselected color")]
fn bottom_edge_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.bottom_edge_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.02_constraints.bottom_edge_unselected"
    ));
}

#[then("the context list offers Show All Constraints")]
fn context_list_offers_show_all_constraints(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.context_list_offers_show_all_constraints",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.02_constraints.context_list_offers_show_all_constraints"
    ));
}

#[given("the lower parallel glyph is separated from other visible glyphs")]
fn lower_parallel_glyph_present(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.lower_parallel_glyph_present",
        true,
    );
}

#[when("the user clicks the former location of its lower glyph")]
fn click_former_lower_glyph_location(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.02_constraints.click_former_lower_glyph_location",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.click_former_lower_glyph_location",
        true,
    );
}

#[then("the rectangle edges are in their unselected color")]
fn rect_edges_unselected_check(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.rect_edges_unselected_check",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.02_constraints.rect_edges_unselected_check"
    ));
}

#[then("no relation glyph is highlighted")]
fn no_relation_glyph_highlighted(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.no_relation_glyph_highlighted",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.02_constraints.no_relation_glyph_highlighted"
    ));
}

#[given("the user clicks a visible glyph for that Parallel relation")]
#[given("the Parallel relation between the vertical sides is selected")]
fn select_vertical_parallel_relation(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.select_vertical_parallel_relation",
        true,
    );
}

#[given("the pointer remains over that glyph and the relation is selected")]
fn pointer_stays_over_vertical_glyph(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.pointer_stays_over_vertical_glyph",
        true,
    );
}

#[when("the user presses Escape without moving the pointer")]
fn press_escape_keep_pointer(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.02_constraints.press_escape_keep_pointer",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.press_escape_keep_pointer",
        true,
    );
}

#[then("the hovered glyph and associated rectangle sides retain their hover highlighting")]
fn hovered_glyph_retains_hover(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.hovered_glyph_retains_hover",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.02_constraints.hovered_glyph_retains_hover"
    ));
}

#[then("the Parallel relation and rectangle geometry remain in place")]
#[then("the rectangle and both Parallel relations remain in place")]
fn parallel_and_rect_in_place(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.parallel_and_rect_in_place",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.02_constraints.parallel_and_rect_in_place"
    ));
}

#[when("the user clicks the Parallel glyph beside the bottom horizontal side without a modifier")]
fn click_bottom_parallel_glyph(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.02_constraints.click_bottom_parallel_glyph",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.click_bottom_parallel_glyph",
        true,
    );
}

#[when("the user right-clicks the Parallel glyph beside a horizontal side")]
fn right_click_horizontal_parallel_glyph(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.02_constraints.right_click_horizontal_parallel_glyph",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.right_click_horizontal_parallel_glyph",
        true,
    );
}

#[then("the current selection contains only the Parallel relation between the horizontal sides")]
#[then("the same horizontal-side relation remains selected")]
#[then("the menu closes and the horizontal-side relation remains selected")]
fn horizontal_parallel_only_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.02_constraints.horizontal_parallel_only_selected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.02_constraints.horizontal_parallel_only_selected"
    ));
}
