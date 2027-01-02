// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 10) (#4306).

use super::ops;
use super::viewport_checks as view;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::pick::{self, Side, Target};
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the tool advances to its next input or returns to Ready")]
fn line_advances(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[when("the user presses Escape while a later placement preview is pending")]
fn cancel_pending_line(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the pending preview is removed")]
fn preview_is_removed(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::has_new(world, "line", 1);
}

#[then("previously accepted geometry remains in the sketch")]
fn accepted_line_remains(world: &mut BddWorld) {
    trace::has_result(world);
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
    view::show_marks(world, true);
    expect::text_shown(world, &[view::HORIZONTAL]);
}

#[given("the circle center is selected in blue")]
#[given("no sketch command is active and the circle center is selected")]
fn select_circle_center(world: &mut BddWorld) {
    view::select(world, Target::CircleCenter);
}

#[when("the user clicks the separate line's visible constraint glyph")]
fn click_separate_line_glyph(world: &mut BddWorld) {
    pick::click_glyph(world, "Horizontal constraint", None);
}

#[given("the line's geometric constraint glyph is selected")]
fn given_line_glyph_selected(world: &mut BddWorld) {
    pick::click_glyph(world, view::HORIZONTAL, None);
    expect::selected(world, 1);
}

#[then("the center marker remains blue")]
#[then("the circle center remains blue")]
fn center_marker_remains_blue(world: &mut BddWorld) {
    view::selected(world, Target::CircleCenter);
}

#[then("the constrained line is blue and its selected glyph is red")]
fn constrained_line_blue_glyph_red(world: &mut BddWorld) {
    view::selected(world, Target::Line);
    view::marks_are(world, view::HORIZONTAL, true);
}

#[then("the menu closes while the center, line, and glyph retain their highlights")]
fn menu_closes_highlights_retained(world: &mut BddWorld) {
    expect::menu_open(world, false);
    view::selected(world, Target::CircleCenter);
    view::selected(world, Target::Line);
    view::marks_are(world, view::HORIZONTAL, true);
}

#[then(
    "the center and line return to their unselected colors and the glyph loses its selection highlight"
)]
fn center_and_line_unselected(world: &mut BddWorld) {
    expect::selected(world, 0);
    view::free(world, Target::CircleCenter);
    view::free(world, Target::Line);
    view::marks_are(world, view::HORIZONTAL, false);
}

#[then("the line, circle, and visible glyph remain in place")]
#[then("the line, visible glyph, and circle remain in place")]
fn line_circle_glyph_in_place(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when("the user clicks the separate circle center without a modifier")]
fn click_separate_circle_center(world: &mut BddWorld) {
    pick::click(world, Target::CircleCenter);
}

#[when("the user right-clicks the separate circle center")]
#[when("the user right-clicks the circle center marker")]
fn right_click_circle_center(world: &mut BddWorld) {
    view::right_click(world, Target::CircleCenter);
}

#[then("the center marker is blue")]
#[then("the circle center is highlighted blue")]
fn center_marker_is_blue(world: &mut BddWorld) {
    expect::selected(world, 1);
    view::selected(world, Target::CircleCenter);
}

#[then("the line returns to its unselected color and its glyph loses its selection highlight")]
fn line_unselected_glyph_not_red(world: &mut BddWorld) {
    view::free(world, Target::Line);
    view::marks_are(world, view::HORIZONTAL, false);
}

#[given(
    "the user creates a Two Point Rectangle and a separate circle, then exits the creation command"
)]
fn create_rect_and_circle(world: &mut BddWorld) {
    pick::draw_rectangle(world);
    pick::seed_circle(world);
}

#[given("the rectangle's parallel constraint glyphs are visible")]
fn rect_parallel_glyphs_visible(world: &mut BddWorld) {
    view::show_marks(world, true);
    expect::text_shown(world, &[view::PARALLEL]);
}

#[given("the user selects a parallel glyph on a vertical rectangle edge")]
#[when("the user clicks a parallel glyph on a vertical rectangle edge")]
fn click_vertical_parallel_glyph(world: &mut BddWorld) {
    pick::click_glyph(world, "Parallel constraint", Some(Side::Left));
}

#[when("the user right-clicks a parallel glyph on a vertical rectangle edge")]
fn right_click_vertical_parallel_glyph(world: &mut BddWorld) {
    pick::look_above_menu(world);
    pick::right_click_glyph(world, "Parallel constraint", Some(Side::Left));
}

#[then("both vertical rectangle edges are blue and their parallel glyphs are red")]
#[then("both vertical rectangle edges appear blue and their parallel glyphs appear red")]
fn vertical_edges_blue_glyphs_red(world: &mut BddWorld) {
    view::sides(world, view::UPRIGHT, true);
    view::marks_are(world, view::PARALLEL, true);
}

#[then("the vertical rectangle edges return to their unselected color")]
fn vertical_edges_unselected(world: &mut BddWorld) {
    view::sides(world, view::UPRIGHT, false);
}
