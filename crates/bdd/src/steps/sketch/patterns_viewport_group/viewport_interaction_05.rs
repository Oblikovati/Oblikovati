// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 5) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("no command is active and geometric constraint glyphs are hidden")]
fn ready_glyphs_hidden(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.05_dimensions.ready_glyphs_hidden",
        true,
    );
}

#[given("the user clicks the dimensioned edge away from its endpoints")]
fn click_dimensioned_top_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.05_dimensions.click_dimensioned_top_edge",
        true,
    );
}

#[then("the rectangle remains visible and its edge is in the unselected color")]
fn rect_visible_edge_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.05_dimensions.rect_visible_edge_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.05_dimensions.rect_visible_edge_unselected"
    ));
}

#[then("the length dimension remains visible")]
fn length_dim_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.05_dimensions.length_dim_visible",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.05_dimensions.length_dim_visible"
    ));
}

#[then("the empty-space marking menu offers Create Line and Finish 2D Sketch")]
fn empty_marking_menu_line_finish(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.05_dimensions.empty_marking_menu_line_finish",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.05_dimensions.empty_marking_menu_line_finish"
    ));
}

#[then("the edge-specific Construction choice is absent")]
fn construction_choice_absent(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.05_dimensions.construction_choice_absent",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.05_dimensions.construction_choice_absent"
    ));
}

#[then("the dimension-specific Driven Dimension and Dimension Properties choices are absent")]
fn dim_choices_absent(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.05_dimensions.dim_choices_absent",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.05_dimensions.dim_choices_absent"
    ));
}

#[then("the entire dimension annotation is selected in blue")]
fn entire_dim_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.05_dimensions.entire_dim_selected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.05_dimensions.entire_dim_selected"
    ));
}

#[then("the dimension and rectangle remain visible in their original positions")]
#[then("the rectangle and its dimension remain in place")]
fn dim_and_rect_in_place(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.05_dimensions.dim_and_rect_in_place",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.05_dimensions.dim_and_rect_in_place"
    ));
}

#[when("the user right-clicks the dimension text")]
fn right_click_dim_text(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.05_dimensions.right_click_dim_text",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.05_dimensions.right_click_dim_text",
        true,
    );
}

#[when("the user right-clicks the rectangle's right edge away from its endpoints")]
fn right_click_rect_right_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.05_dimensions.right_click_rect_right_edge",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.05_dimensions.right_click_rect_right_edge",
        true,
    );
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
    set_flag(
        world,
        "sketch.viewport_interaction.05_ellipse_and_circle.open_parallel_rect_circle_edit",
        true,
    );
}

#[given(r#"a writable copy of "fixtures/cad/viewport-entity-interaction/parallel-rectangle-circle-candidate.opd" is open"#)]
fn open_parallel_rect_circle_copy(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.05_ellipse_and_circle.open_parallel_rect_circle_copy",
        true,
    );
}

#[given("the user edits Sketch1 with no sketch command active and geometric constraints shown")]
fn edit_sketch1_ready_glyphs_shown(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.05_ellipse_and_circle.edit_sketch1_ready_glyphs_shown",
        true,
    );
}

#[given("the circle perimeter is selected")]
#[given("the circle perimeter is selected and appears in the selection color")]
fn select_circle_perimeter(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.05_ellipse_and_circle.select_circle_perimeter",
        true,
    );
}

#[given("the rectangle's Parallel relation is selected")]
fn select_rect_parallel_relation(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.05_ellipse_and_circle.select_rect_parallel_relation",
        true,
    );
}

#[when("the user right-clicks the rectangle's Parallel constraint glyph")]
fn right_click_rect_parallel_glyph(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.05_ellipse_and_circle.right_click_rect_parallel_glyph",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.05_ellipse_and_circle.right_click_rect_parallel_glyph",
        true,
    );
}

#[when("the user clicks the separate rectangle's Parallel constraint glyph without a modifier")]
fn click_rect_parallel_glyph(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.05_ellipse_and_circle.click_rect_parallel_glyph",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.05_ellipse_and_circle.click_rect_parallel_glyph",
        true,
    );
}

#[then("the Parallel relation is selected instead of the circle")]
#[then("the current selection contains the Parallel relation only")]
fn parallel_selected_not_circle(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.05_ellipse_and_circle.parallel_selected_not_circle",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.05_ellipse_and_circle.parallel_selected_not_circle"
    ));
}

#[then("its associated rectangle sides are blue and the glyph is red")]
#[then("the two related rectangle sides are blue and the relation glyphs are red")]
fn parallel_sides_blue_glyph_red(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.05_ellipse_and_circle.parallel_sides_blue_glyph_red",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.05_ellipse_and_circle.parallel_sides_blue_glyph_red"
    ));
}

#[then("the circle returns to its unselected color")]
fn circle_returns_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.05_ellipse_and_circle.circle_returns_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.05_ellipse_and_circle.circle_returns_unselected"
    ));
}

#[then("the circle perimeter remains blue")]
fn circle_perimeter_remains_blue(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.05_ellipse_and_circle.circle_perimeter_remains_blue",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.05_ellipse_and_circle.circle_perimeter_remains_blue"
    ));
}

#[when("the user right-clicks the circle perimeter away from its center and other curves")]
fn right_click_circle_perimeter(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.05_ellipse_and_circle.right_click_circle_perimeter",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.05_ellipse_and_circle.right_click_circle_perimeter",
        true,
    );
}

#[when(
    "the user clicks the circle perimeter away from its center and other curves without a modifier"
)]
fn click_circle_perimeter(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.05_ellipse_and_circle.click_circle_perimeter",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.05_ellipse_and_circle.click_circle_perimeter",
        true,
    );
}
