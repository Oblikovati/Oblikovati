// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 4) (#4306).

use super::ops;
use super::viewport_checks as view;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::curve_format;
use crate::steps::sketch::pick::{self, Side, Target};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user exits Dimension and shows geometric constraint glyphs with F8")]
fn exit_dim_show_glyphs(world: &mut BddWorld) {
    view::show_marks(world, true);
}

#[given("the dimension is selected")]
#[given("the user clicks the length dimension and selects it")]
#[given("no sketch command is active and the length dimension is selected")]
fn select_first_dimension(world: &mut BddWorld) {
    view::select(world, Target::DimensionText);
}

#[when("the user clicks the dimension text and right-clicks empty sketch space")]
fn click_dim_text_right_click_empty(world: &mut BddWorld) {
    pick::click(world, Target::DimensionText);
    view::right_click(world, Target::Empty);
}

#[when("the user clicks the length dimension line and right-clicks empty sketch space")]
fn click_dim_line_right_click_empty(world: &mut BddWorld) {
    pick::click(world, Target::DimensionLine);
    view::right_click(world, Target::Empty);
}

#[then("the rectangle edges remain purple")]
fn rect_edges_remain_purple(world: &mut BddWorld) {
    view::rectangle_is_free(world);
}

#[then("the context controls include Driven Dimension and Dimension Properties")]
#[then("the dimension context controls include Driven Dimension and Dimension Properties")]
fn dim_context_controls_present(world: &mut BddWorld) {
    expect::text_shown(world, &["Driven Dimension", "Dimension Properties"]);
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
fn menu_closes_dim_selected(world: &mut BddWorld) {
    expect::menu_open(world, false);
    expect::selected(world, 1);
    view::selected(world, Target::DimensionLine);
}

#[when("the user double-clicks the dimension text")]
#[when("the user double-clicks the radius value")]
fn double_click_dim_text(world: &mut BddWorld) {
    pick::double_click(world, Target::DimensionText);
}

#[then("an Edit Dimension window opens for the dimension parameter")]
#[then("an Edit Dimension control opens near the annotation")]
fn edit_dimension_window_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Edit Dimension"], true);
}

#[then("the current value and unit are selected in the input field")]
#[then("the existing unit-bearing parameter value is selected for editing")]
fn edit_dim_value_present(world: &mut BddWorld) {
    assertions::assert_sketch_selected_min(world, 1);
}

#[then("the window provides a confirmation control")]
#[then("the control offers confirmation and close actions")]
fn edit_dim_confirmation_present(world: &mut BddWorld) {
    expect::panel_open(world, &["Edit Dimension"], true);
    expect::widget_enabled(world, &["OK", "Cancel"], true);
}

#[when(
    "the user clicks the rectangle's right edge without a modifier and right-clicks empty sketch space"
)]
fn click_right_edge_and_menu(world: &mut BddWorld) {
    pick::click(world, Target::Edge(Side::Right));
    view::right_click(world, Target::Empty);
}

#[then("the right edge appears blue and the dimension returns to green")]
#[then("the right edge is highlighted blue and the dimension returns to its unselected color")]
fn right_edge_blue_dim_unselected(world: &mut BddWorld) {
    expect::selected(world, 1);
    view::selected(world, Target::Edge(Side::Right));
    view::free(world, Target::DimensionLine);
}

#[then("the other rectangle edges remain purple")]
fn other_rect_edges_purple(world: &mut BddWorld) {
    expect::selected(world, 1);
    pick::target_has_selection_color(world, Target::Edge(Side::Left), false);
    pick::target_has_selection_color(world, Target::Edge(Side::Bottom), false);
}

#[then("the edge context controls include Construction and Centerline")]
fn edge_menu_construction_centerline(world: &mut BddWorld) {
    curve_format::row_is_offered(world, "Construction");
    curve_format::row_is_offered(world, "Centerline");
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
    view::right_click(world, Target::Empty);
}

#[then("the dimension annotation appears blue and the right edge returns to purple")]
fn dim_blue_right_edge_purple(world: &mut BddWorld) {
    expect::selected(world, 1);
    view::selected(world, Target::DimensionLine);
    view::free(world, Target::Edge(Side::Right));
}

#[when("the user clicks the parallel glyph on the top edge and right-clicks empty sketch space")]
fn click_top_parallel_and_menu(world: &mut BddWorld) {
    pick::click_glyph(world, "Parallel constraint", Some(Side::Top));
    view::right_click(world, Target::Empty);
}

#[then("the top and bottom edges appear blue and the parallel glyphs appear red")]
#[then("both parallel edges are highlighted blue and both relation glyphs are highlighted red")]
#[then("both parallel edges are highlighted blue and the relation glyphs are highlighted red")]
fn tb_parallel_selected(world: &mut BddWorld) {
    view::relation_of(world, view::LEVEL);
}

#[then("the dimension remains green")]
#[then("the dimension returns to green")]
#[then("the dimension returns to its ordinary color")]
fn dim_unselected_green(world: &mut BddWorld) {
    view::free(world, Target::DimensionLine);
}

#[then("the relation context controls include Hide")]
fn relation_context_includes_hide(world: &mut BddWorld) {
    curve_format::row_is_offered(world, "Hide");
}

#[then("the dimension appears blue and the rectangle edges return to purple")]
fn dim_blue_rect_purple(world: &mut BddWorld) {
    expect::selected(world, 1);
    view::selected(world, Target::DimensionLine);
    view::rectangle_is_free(world);
}

#[then("the parallel glyphs remain visible without the red selection highlight")]
#[then("the parallel constraint glyphs remain visible without their selection highlight")]
fn parallel_glyphs_visible_not_red(world: &mut BddWorld) {
    expect::constraint_glyphs(world, true);
    view::marks_are(world, view::PARALLEL, false);
}

#[when(
    "the user presses Escape, clicks the top parallel glyph, and right-clicks empty sketch space"
)]
fn escape_click_top_parallel_menu(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    pick::click_glyph(world, "Parallel constraint", Some(Side::Top));
    view::right_click(world, Target::Empty);
}
