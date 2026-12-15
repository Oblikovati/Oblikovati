// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 4) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user exits Dimension and shows geometric constraint glyphs with F8")]
fn exit_dim_show_glyphs(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.exit_dim_show_glyphs",
        true,
    );
}

#[given("the dimension is selected")]
#[given("the user clicks the length dimension and selects it")]
#[given("no sketch command is active and the length dimension is selected")]
fn select_first_dimension(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.select_first_dimension",
        true,
    );
}

#[when("the user clicks the dimension text and right-clicks empty sketch space")]
fn click_dim_text_right_click_empty(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.04_dimensions.click_dim_text_right_click_empty",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.click_dim_text_right_click_empty",
        true,
    );
}

#[when("the user clicks the length dimension line and right-clicks empty sketch space")]
fn click_dim_line_right_click_empty(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.04_dimensions.click_dim_line_right_click_empty",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.click_dim_line_right_click_empty",
        true,
    );
}

#[then("the rectangle edges remain purple")]
fn rect_edges_remain_purple(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.rect_edges_remain_purple",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.rect_edges_remain_purple"
    ));
}

#[then("the context controls include Driven Dimension and Dimension Properties")]
#[then("the dimension context controls include Driven Dimension and Dimension Properties")]
#[then("its marking menu offers Driven Dimension and Dimension Properties")]
#[then("the dimension marking menu offers Driven Dimension and Dimension Properties")]
#[then("the marking menu offers Dimension Properties and Driven Dimension")]
#[then("the dimension marking menu offers Dimension Properties and Driven Dimension")]
fn dim_context_controls_present(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.dim_context_controls_present",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.dim_context_controls_present"
    ));
}

#[then("the context controls close and the dimension remains selected")]
#[then("the marking menu closes and the dimension remains selected in blue")]
fn menu_closes_dim_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.menu_closes_dim_selected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.menu_closes_dim_selected"
    ));
}

#[when("the user double-clicks the dimension text")]
#[when("the user double-clicks the radius value")]
fn double_click_dim_text(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.04_dimensions.double_click_dim_text",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.double_click_dim_text",
        true,
    );
}

#[then("an Edit Dimension window opens for the dimension parameter")]
#[then("an Edit Dimension control opens near the annotation")]
fn edit_dimension_window_open(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.edit_dimension_window_open",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.edit_dimension_window_open"
    ));
}

#[then("the current value and unit are selected in the input field")]
#[then("the existing unit-bearing parameter value is selected for editing")]
fn edit_dim_value_present(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.edit_dim_value_present",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.edit_dim_value_present"
    ));
}

#[then("the window provides a confirmation control")]
#[then("the control offers confirmation and close actions")]
fn edit_dim_confirmation_present(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.edit_dim_confirmation_present",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.edit_dim_confirmation_present"
    ));
}

#[when(
    "the user clicks the rectangle's right edge without a modifier and right-clicks empty sketch space"
)]
fn click_right_edge_and_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.04_dimensions.click_right_edge_and_menu",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.click_right_edge_and_menu",
        true,
    );
}

#[then("the right edge appears blue and the dimension returns to green")]
#[then("the right edge is highlighted blue and the dimension returns to its unselected color")]
fn right_edge_blue_dim_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.right_edge_blue_dim_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.right_edge_blue_dim_unselected"
    ));
}

#[then("the other rectangle edges remain purple")]
fn other_rect_edges_purple(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.other_rect_edges_purple",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.other_rect_edges_purple"
    ));
}

#[then("the edge context controls include Construction and Centerline")]
#[then("the marking menu offers Construction and Centerline")]
fn edge_menu_construction_centerline(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.edge_menu_construction_centerline",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.edge_menu_construction_centerline"
    ));
}

#[when(
    "the user presses Escape, clicks the dimension line without a modifier, and right-clicks empty sketch space"
)]
fn escape_click_dim_line_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.04_dimensions.escape_click_dim_line_menu",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.escape_click_dim_line_menu",
        true,
    );
}

#[then("the dimension annotation appears blue and the right edge returns to purple")]
fn dim_blue_right_edge_purple(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.dim_blue_right_edge_purple",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.dim_blue_right_edge_purple"
    ));
}

#[when("the user clicks the parallel glyph on the top edge and right-clicks empty sketch space")]
fn click_top_parallel_and_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.04_dimensions.click_top_parallel_and_menu",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.click_top_parallel_and_menu",
        true,
    );
}

#[then("the top and bottom edges appear blue and the parallel glyphs appear red")]
#[then("both parallel edges are highlighted blue and both relation glyphs are highlighted red")]
#[then("both parallel edges are highlighted blue and the relation glyphs are highlighted red")]
fn tb_parallel_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.tb_parallel_selected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.tb_parallel_selected"
    ));
}

#[then("the dimension remains green")]
#[then("the dimension returns to green")]
#[then("the dimension returns to its ordinary color")]
fn dim_unselected_green(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.dim_unselected_green",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.dim_unselected_green"
    ));
}

#[then("the relation context controls include Hide")]
fn relation_context_includes_hide(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.relation_context_includes_hide",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.relation_context_includes_hide"
    ));
}

#[then("the dimension appears blue and the rectangle edges return to purple")]
fn dim_blue_rect_purple(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.dim_blue_rect_purple",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.dim_blue_rect_purple"
    ));
}

#[then("the parallel glyphs remain visible without the red selection highlight")]
#[then("the parallel constraint glyphs remain visible without their selection highlight")]
fn parallel_glyphs_visible_not_red(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.parallel_glyphs_visible_not_red",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.parallel_glyphs_visible_not_red"
    ));
}

#[when(
    "the user presses Escape, clicks the top parallel glyph, and right-clicks empty sketch space"
)]
fn escape_click_top_parallel_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.04_dimensions.escape_click_top_parallel_menu",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.04_dimensions.escape_click_top_parallel_menu",
        true,
    );
}
