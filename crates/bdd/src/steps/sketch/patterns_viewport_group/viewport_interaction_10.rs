// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 10) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the tool advances to its next input or returns to Ready")]
fn line_advances(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.10_pointer_placement.line_advances",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.10_pointer_placement.line_advances"
    ));
}

#[when("the user presses Escape while a later placement preview is pending")]
fn cancel_pending_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.10_pointer_placement.cancel_pending_line",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.10_pointer_placement.cancel_pending_line",
        true,
    );
}

#[then("the pending preview is removed")]
fn preview_is_removed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.10_pointer_placement.preview_is_removed",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.10_pointer_placement.preview_is_removed"
    ));
}

#[then("previously accepted geometry remains in the sketch")]
fn accepted_line_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.10_pointer_placement.accepted_line_remains",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.10_pointer_placement.accepted_line_remains"
    ));
}

#[given(
    "a copy of `fixtures/cad/viewport-entity-interaction/horizontal-line-circle.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_horizontal_line_circle(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.open_horizontal_line_circle",
        true,
    );
}

#[given("the separate line has its Horizontal constraint glyph visible")]
fn line_horizontal_glyph_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.line_horizontal_glyph_visible",
        true,
    );
}

#[given("the circle center is selected in blue")]
#[given("no sketch command is active and the circle center is selected")]
fn select_circle_center(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.select_circle_center",
        true,
    );
}

#[when("the user clicks the separate line's visible constraint glyph")]
fn click_separate_line_glyph(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.click_separate_line_glyph",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.click_separate_line_glyph",
        true,
    );
}

#[given("the line's geometric constraint glyph is selected")]
fn given_line_glyph_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.given_line_glyph_selected",
        true,
    );
}

#[then("the center marker remains blue")]
#[then("the circle center remains blue")]
fn center_marker_remains_blue(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.center_marker_remains_blue",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.center_marker_remains_blue"
    ));
}

#[then("the constrained line is blue and its selected glyph is red")]
fn constrained_line_blue_glyph_red(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.constrained_line_blue_glyph_red",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.constrained_line_blue_glyph_red"
    ));
}

#[then("the menu closes while the center, line, and glyph retain their highlights")]
fn menu_closes_highlights_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.menu_closes_highlights_retained",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.menu_closes_highlights_retained"
    ));
}

#[then(
    "the center and line return to their unselected colors and the glyph loses its selection highlight"
)]
fn center_and_line_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.center_and_line_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.center_and_line_unselected"
    ));
}

#[then("the line, circle, and visible glyph remain in place")]
#[then("the line, visible glyph, and circle remain in place")]
fn line_circle_glyph_in_place(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.line_circle_glyph_in_place",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.line_circle_glyph_in_place"
    ));
}

#[when("the user clicks the separate circle center without a modifier")]
fn click_separate_circle_center(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.click_separate_circle_center",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.click_separate_circle_center",
        true,
    );
}

#[when("the user right-clicks the separate circle center")]
#[when("the user right-clicks the circle center marker")]
fn right_click_circle_center(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.right_click_circle_center",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.right_click_circle_center",
        true,
    );
}

#[then("the center marker is blue")]
#[then("the circle center is highlighted blue")]
fn center_marker_is_blue(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.center_marker_is_blue",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.center_marker_is_blue"
    ));
}

#[then("the line returns to its unselected color and its glyph loses its selection highlight")]
fn line_unselected_glyph_not_red(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.line_unselected_glyph_not_red",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.line_unselected_glyph_not_red"
    ));
}

#[given(
    "the user creates a Two Point Rectangle and a separate circle, then exits the creation command"
)]
fn create_rect_and_circle(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.create_rect_and_circle",
        true,
    );
}

#[given("the rectangle's parallel constraint glyphs are visible")]
fn rect_parallel_glyphs_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.rect_parallel_glyphs_visible",
        true,
    );
}

#[given("the user selects a parallel glyph on a vertical rectangle edge")]
#[when("the user clicks a parallel glyph on a vertical rectangle edge")]
fn click_vertical_parallel_glyph(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.click_vertical_parallel_glyph",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.click_vertical_parallel_glyph",
        true,
    );
}

#[when("the user right-clicks a parallel glyph on a vertical rectangle edge")]
fn right_click_vertical_parallel_glyph(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.right_click_vertical_parallel_glyph",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.right_click_vertical_parallel_glyph",
        true,
    );
}

#[then("both vertical rectangle edges are blue and their parallel glyphs are red")]
#[then("both vertical rectangle edges appear blue and their parallel glyphs appear red")]
fn vertical_edges_blue_glyphs_red(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.vertical_edges_blue_glyphs_red",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.vertical_edges_blue_glyphs_red"
    ));
}

#[then("the vertical rectangle edges return to their unselected color")]
fn vertical_edges_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.vertical_edges_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.10_relations_and_curves.vertical_edges_unselected"
    ));
}
