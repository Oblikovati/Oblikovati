// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 10) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::pick::{self, Target};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the tool advances to its next input or returns to Ready")]
fn line_advances(_world: &mut BddWorld) {
    expect::not_implemented("the tool advances to its next input or returns to Ready");
}

#[when("the user presses Escape while a later placement preview is pending")]
fn cancel_pending_line(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the pending preview is removed")]
fn preview_is_removed(_world: &mut BddWorld) {
    expect::not_implemented("the pending preview is removed");
}

#[then("previously accepted geometry remains in the sketch")]
fn accepted_line_remains(_world: &mut BddWorld) {
    expect::not_implemented("previously accepted geometry remains in the sketch");
}

#[given(
    "a copy of `fixtures/cad/viewport-entity-interaction/horizontal-line-circle.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_horizontal_line_circle(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/viewport-entity-interaction/horizontal-line-circle.opd",
    );
}

#[given("the separate line has its Horizontal constraint glyph visible")]
fn line_horizontal_glyph_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the circle center is selected in blue")]
#[given("no sketch command is active and the circle center is selected")]
fn select_circle_center(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user clicks the separate line's visible constraint glyph")]
fn click_separate_line_glyph(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the line's geometric constraint glyph is selected")]
fn given_line_glyph_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the center marker remains blue")]
#[then("the circle center remains blue")]
fn center_marker_remains_blue(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the constrained line is blue and its selected glyph is red")]
fn constrained_line_blue_glyph_red(_world: &mut BddWorld) {
    expect::not_implemented("the constrained line is blue and its selected glyph is red");
}

#[then("the menu closes while the center, line, and glyph retain their highlights")]
fn menu_closes_highlights_retained(_world: &mut BddWorld) {
    expect::not_implemented(
        "the menu closes while the center, line, and glyph retain their highlights",
    );
}

#[then(
    "the center and line return to their unselected colors and the glyph loses its selection highlight"
)]
fn center_and_line_unselected(_world: &mut BddWorld) {
    expect::not_implemented(
        "the center and line return to their unselected colors and the glyph loses its selection highlight",
    );
}

#[then("the line, circle, and visible glyph remain in place")]
#[then("the line, visible glyph, and circle remain in place")]
fn line_circle_glyph_in_place(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user clicks the separate circle center without a modifier")]
fn click_separate_circle_center(world: &mut BddWorld) {
    pick::click(world, Target::CircleCenter);
}

#[when("the user right-clicks the separate circle center")]
#[when("the user right-clicks the circle center marker")]
fn right_click_circle_center(world: &mut BddWorld) {
    pick::right_click(world, Target::CircleCenter);
}

#[then("the center marker is blue")]
#[then("the circle center is highlighted blue")]
fn center_marker_is_blue(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the line returns to its unselected color and its glyph loses its selection highlight")]
fn line_unselected_glyph_not_red(_world: &mut BddWorld) {
    expect::not_implemented(
        "the line returns to its unselected color and its glyph loses its selection highlight",
    );
}

#[given(
    "the user creates a Two Point Rectangle and a separate circle, then exits the creation command"
)]
fn create_rect_and_circle(world: &mut BddWorld) {
    pick::seed_rectangle_and_circle(world);
}

#[given("the rectangle's parallel constraint glyphs are visible")]
fn rect_parallel_glyphs_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user selects a parallel glyph on a vertical rectangle edge")]
#[when("the user clicks a parallel glyph on a vertical rectangle edge")]
fn click_vertical_parallel_glyph(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user right-clicks a parallel glyph on a vertical rectangle edge")]
fn right_click_vertical_parallel_glyph(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("both vertical rectangle edges are blue and their parallel glyphs are red")]
#[then("both vertical rectangle edges appear blue and their parallel glyphs appear red")]
fn vertical_edges_blue_glyphs_red(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the vertical rectangle edges return to their unselected color")]
fn vertical_edges_unselected(_world: &mut BddWorld) {
    expect::not_implemented("the vertical rectangle edges return to their unselected color");
}
