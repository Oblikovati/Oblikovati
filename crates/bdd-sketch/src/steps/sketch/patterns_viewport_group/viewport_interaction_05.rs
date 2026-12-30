// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 5) (#4306).

use super::ops;
use super::viewport_checks as view;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::curve_format;
use crate::steps::sketch::pick::{self, Side, Target};
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("no command is active and geometric constraint glyphs are hidden")]
fn ready_glyphs_hidden(world: &mut BddWorld) {
    view::show_marks(world, false);
}

#[given("the user clicks the dimensioned edge away from its endpoints")]
fn click_dimensioned_top_edge(world: &mut BddWorld) {
    view::select(world, Target::Edge(Side::Top));
}

#[then("the rectangle remains visible and its edge is in the unselected color")]
fn rect_visible_edge_unselected(world: &mut BddWorld) {
    expect::selected(world, 0);
    view::free(world, Target::Edge(Side::Top));
}

#[then("the length dimension remains visible")]
fn length_dim_visible(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[then("the empty-space marking menu offers Create Line and Finish 2D Sketch")]
fn empty_marking_menu_line_finish(world: &mut BddWorld) {
    expect::text_shown(world, &["Create Line", "Finish 2D Sketch"]);
}

#[then("the edge-specific Construction choice is absent")]
fn construction_choice_absent(world: &mut BddWorld) {
    expect::menu_open(world, true);
    curve_format::row_is_absent(world, "Construction");
}

#[then("the dimension-specific Driven Dimension and Dimension Properties choices are absent")]
fn dim_choices_absent(world: &mut BddWorld) {
    expect::menu_open(world, true);
    expect::text_absent(world, &["Driven Dimension", "Dimension Properties"]);
}

#[then("the entire dimension annotation is selected in blue")]
fn entire_dim_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    view::selected(world, Target::DimensionLine);
}

#[then("the dimension and rectangle remain visible in their original positions")]
#[then("the rectangle and its dimension remain in place")]
fn dim_and_rect_in_place(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[when("the user right-clicks the dimension text")]
fn right_click_dim_text(world: &mut BddWorld) {
    // The dimension line is then longer than the menu, which opens on its text.
    pick::look_beside_menu(world, pick::DRAWN_TOP);
    pick::right_click(world, Target::DimensionText);
}

#[when("the user right-clicks the rectangle's right edge away from its endpoints")]
fn right_click_rect_right_edge(world: &mut BddWorld) {
    view::right_click(world, Target::Edge(Side::Right));
}

#[given(
    "`fixtures/cad/viewport-entity-interaction/parallel-rectangle-circle-candidate.opd` is open with Sketch1 being edited in Right view"
)]
#[given(
    "a native part fixture contains an editable 2D sketch with a circle and a separate rectangle whose opposite sides have a Parallel relation"
)]
#[given(
    "a native part fixture contains an editable 2D sketch with a circle and a separate rectangle with a Parallel relation"
)]
fn open_parallel_rect_circle_edit(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/viewport-entity-interaction/parallel-rectangle-circle-candidate.opd",
    );
}

#[given(r#"a writable copy of "fixtures/cad/viewport-entity-interaction/parallel-rectangle-circle-candidate.opd" is open"#)]
fn open_parallel_rect_circle_copy(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/viewport-entity-interaction/parallel-rectangle-circle-candidate.opd",
    );
}

#[given("the user edits Sketch1 with no sketch command active and geometric constraints shown")]
fn edit_sketch1_ready_glyphs_shown(world: &mut BddWorld) {
    view::show_marks(world, true);
}

#[given("the circle perimeter is selected")]
#[given("the circle perimeter is selected and appears in the selection color")]
fn select_circle_perimeter(world: &mut BddWorld) {
    view::select(world, Target::CirclePerimeter);
}

#[given("the rectangle's Parallel relation is selected")]
fn select_rect_parallel_relation(world: &mut BddWorld) {
    pick::click_glyph(world, view::PARALLEL, None);
    expect::selected(world, 1);
}

#[when("the user right-clicks the rectangle's Parallel constraint glyph")]
fn right_click_rect_parallel_glyph(world: &mut BddWorld) {
    pick::look_above_menu(world);
    pick::right_click_glyph(world, "Parallel constraint", None);
}

#[when("the user clicks the separate rectangle's Parallel constraint glyph without a modifier")]
fn click_rect_parallel_glyph(world: &mut BddWorld) {
    pick::click_glyph(world, "Parallel constraint", None);
}

#[then("the Parallel relation is selected instead of the circle")]
#[then("the current selection contains the Parallel relation only")]
fn parallel_selected_not_circle(world: &mut BddWorld) {
    expect::selected(world, 1);
    view::marks_are(world, view::PARALLEL, true);
}

#[then("its associated rectangle sides are blue and the glyph is red")]
#[then("the two related rectangle sides are blue and the relation glyphs are red")]
fn parallel_sides_blue_glyph_red(world: &mut BddWorld) {
    expect::widget_checked(world, &["Parallel constraint"], true);
    expect::selected(world, 1);
    view_colors::shows(world, view_colors::RED, true);
}

#[then("the circle returns to its unselected color")]
fn circle_returns_unselected(world: &mut BddWorld) {
    view::free(world, Target::CirclePerimeter);
}

#[then("the circle perimeter remains blue")]
fn circle_perimeter_remains_blue(world: &mut BddWorld) {
    view::selected(world, Target::CirclePerimeter);
}

#[when("the user right-clicks the circle perimeter away from its center and other curves")]
fn right_click_circle_perimeter(world: &mut BddWorld) {
    view::right_click(world, Target::CirclePerimeter);
}

#[when(
    "the user clicks the circle perimeter away from its center and other curves without a modifier"
)]
fn click_circle_perimeter(world: &mut BddWorld) {
    pick::click(world, Target::CirclePerimeter);
}
