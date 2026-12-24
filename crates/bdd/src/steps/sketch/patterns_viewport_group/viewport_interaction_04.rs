// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 4) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::pick::{self, Side, Target};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user exits Dimension and shows geometric constraint glyphs with F8")]
fn exit_dim_show_glyphs(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the dimension is selected")]
#[given("the user clicks the length dimension and selects it")]
#[given("no sketch command is active and the length dimension is selected")]
fn select_first_dimension(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user clicks the dimension text and right-clicks empty sketch space")]
fn click_dim_text_right_click_empty(world: &mut BddWorld) {
    pick::click(world, Target::DimensionText);
    pick::right_click(world, Target::Empty);
}

#[when("the user clicks the length dimension line and right-clicks empty sketch space")]
fn click_dim_line_right_click_empty(world: &mut BddWorld) {
    pick::click(world, Target::DimensionLine);
    pick::right_click(world, Target::Empty);
}

#[then("the rectangle edges remain purple")]
fn rect_edges_remain_purple(_world: &mut BddWorld) {
    expect::not_implemented("the rectangle edges remain purple");
}

#[then("the context controls include Driven Dimension and Dimension Properties")]
#[then("the dimension context controls include Driven Dimension and Dimension Properties")]
fn dim_context_controls_present(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("its marking menu offers Driven Dimension and Dimension Properties")]
#[then("the dimension marking menu offers Driven Dimension and Dimension Properties")]
fn dim_context_controls_present_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Driven Dimension", "Dimension Properties"]);
}

#[then("the marking menu offers Dimension Properties and Driven Dimension")]
#[then("the dimension marking menu offers Dimension Properties and Driven Dimension")]
fn dim_context_controls_present_3(world: &mut BddWorld) {
    expect::text_shown(world, &["Dimension Properties", "Driven Dimension"]);
}

#[then("the context controls close and the dimension remains selected")]
#[then("the marking menu closes and the dimension remains selected in blue")]
fn menu_closes_dim_selected(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user double-clicks the dimension text")]
#[when("the user double-clicks the radius value")]
fn double_click_dim_text(world: &mut BddWorld) {
    pick::double_click(world, Target::DimensionText);
}

#[then("an Edit Dimension window opens for the dimension parameter")]
#[then("an Edit Dimension control opens near the annotation")]
fn edit_dimension_window_open(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the current value and unit are selected in the input field")]
#[then("the existing unit-bearing parameter value is selected for editing")]
fn edit_dim_value_present(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the window provides a confirmation control")]
#[then("the control offers confirmation and close actions")]
fn edit_dim_confirmation_present(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when(
    "the user clicks the rectangle's right edge without a modifier and right-clicks empty sketch space"
)]
fn click_right_edge_and_menu(world: &mut BddWorld) {
    pick::click(world, Target::Edge(Side::Right));
    pick::right_click(world, Target::Empty);
}

#[then("the right edge appears blue and the dimension returns to green")]
#[then("the right edge is highlighted blue and the dimension returns to its unselected color")]
fn right_edge_blue_dim_unselected(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the other rectangle edges remain purple")]
fn other_rect_edges_purple(_world: &mut BddWorld) {
    expect::not_implemented("the other rectangle edges remain purple");
}

#[then("the edge context controls include Construction and Centerline")]
fn edge_menu_construction_centerline(_world: &mut BddWorld) {
    expect::not_implemented("the edge context controls include Construction and Centerline");
}

#[then("the marking menu offers Construction and Centerline")]
fn edge_menu_construction_centerline_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Construction", "Centerline"]);
}

#[when(
    "the user presses Escape, clicks the dimension line without a modifier, and right-clicks empty sketch space"
)]
fn escape_click_dim_line_menu(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    pick::click(world, Target::DimensionLine);
    pick::right_click(world, Target::Empty);
}

#[then("the dimension annotation appears blue and the right edge returns to purple")]
fn dim_blue_right_edge_purple(_world: &mut BddWorld) {
    expect::not_implemented(
        "the dimension annotation appears blue and the right edge returns to purple",
    );
}

#[when("the user clicks the parallel glyph on the top edge and right-clicks empty sketch space")]
fn click_top_parallel_and_menu(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the top and bottom edges appear blue and the parallel glyphs appear red")]
#[then("both parallel edges are highlighted blue and both relation glyphs are highlighted red")]
#[then("both parallel edges are highlighted blue and the relation glyphs are highlighted red")]
fn tb_parallel_selected(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the dimension remains green")]
#[then("the dimension returns to green")]
#[then("the dimension returns to its ordinary color")]
fn dim_unselected_green(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the relation context controls include Hide")]
fn relation_context_includes_hide(_world: &mut BddWorld) {
    expect::not_implemented("the relation context controls include Hide");
}

#[then("the dimension appears blue and the rectangle edges return to purple")]
fn dim_blue_rect_purple(_world: &mut BddWorld) {
    expect::not_implemented("the dimension appears blue and the rectangle edges return to purple");
}

#[then("the parallel glyphs remain visible without the red selection highlight")]
#[then("the parallel constraint glyphs remain visible without their selection highlight")]
fn parallel_glyphs_visible_not_red(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when(
    "the user presses Escape, clicks the top parallel glyph, and right-clicks empty sketch space"
)]
fn escape_click_top_parallel_menu(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
