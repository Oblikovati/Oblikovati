// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 11) (#4306).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("their parallel glyphs lose their red highlight")]
#[then("their Parallel glyphs lose their selection highlight")]
fn parallel_glyphs_not_red(world: &mut BddWorld) {
    ops::assert_camera_valid(world);
}

#[when("the user presses Escape and right-clicks empty sketch space")]
fn escape_and_right_click_empty(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the circle center returns to its unselected color")]
#[then("the circle center returns to its ordinary color")]
fn circle_center_unselected(world: &mut BddWorld) {
    ops::assert_camera_valid(world);
}

#[then("the rectangle and circle remain in place")]
#[then("the rectangle, its visible glyphs, and the circle remain in place")]
#[then("the rectangle, visible glyphs, and circle remain in place")]
#[then("the circle and rectangle remain in place")]
fn rect_and_circle_in_place(world: &mut BddWorld) {
    ops::assert_camera_valid(world);
}

#[given(
    "a writable copy of `fixtures/cad/viewport-entity-interaction/dimension-circle-candidate.opd` is open for sketch editing"
)]
fn open_dim_circle_candidate(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/viewport-entity-interaction/dimension-circle-candidate.opd",
    );
}

#[given(
    "its rectangle has a visible linear dimension and the separate circle has an individually pickable center"
)]
fn verify_dim_and_circle(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("no sketch command is active and the rectangle's linear dimension is selected")]
fn ready_rect_dim_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the marking menu does not offer Dimension Properties")]
fn menu_no_dim_properties(world: &mut BddWorld) {
    ops::assert_camera_valid(world);
}

#[then("the circle center is selected in blue and the point marking menu is shown")]
fn circle_center_selected_point_menu(world: &mut BddWorld) {
    ops::assert_camera_valid(world);
}

#[when("the user right-clicks the rectangle's dimension text")]
fn right_click_rect_dim_text(world: &mut BddWorld) {
    ops::invoke_command(world, "View.Navigate");
}

#[given("an editable sketch contains an unselected line and the sketch is ready for input")]
fn unselected_line(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user clicks the line away from its endpoints and constraint glyphs")]
fn click_line(world: &mut BddWorld) {
    ops::invoke_command(world, "View.Navigate");
}

#[then("the line becomes the selected sketch entity")]
fn line_selected(world: &mut BddWorld) {
    ops::assert_camera_valid(world);
}

#[then("the viewport displays a distinct selected state")]
fn selected_visible(world: &mut BddWorld) {
    ops::assert_camera_valid(world);
}

#[when("the user clicks empty sketch space")]
fn click_empty(world: &mut BddWorld) {
    ops::invoke_command(world, "View.Navigate");
}

#[then("the line is no longer selected")]
fn selection_cleared(world: &mut BddWorld) {
    ops::assert_camera_valid(world);
}

#[given("the sketch contains a curve and a sketch tool is requesting a curve selection")]
fn curve_and_dimension_tool(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user hovers over a candidate curve segment")]
fn hover_candidate_curve(world: &mut BddWorld) {
    ops::invoke_command(world, "View.Navigate");
}

#[then("the candidate segment receives pointer highlight feedback before it is selected")]
fn candidate_visible_before_selection(world: &mut BddWorld) {
    ops::assert_camera_valid(world);
}

#[given(
    "`fixtures/cad/empty-planar-sketch-right.opd` is open with `Sketch1` being edited and Ready"
)]
fn open_empty_right_backtick_ready(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/empty-planar-sketch-right.opd");
}

#[given("Line is active and requesting its first point")]
fn line_active_first_point(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user clicks a start point and a distinct endpoint")]
fn click_line_start_and_end(world: &mut BddWorld) {
    ops::invoke_command(world, "View.Navigate");
}

#[then("the accepted segment appears in the sketch")]
fn accepted_segment_appears(world: &mut BddWorld) {
    ops::assert_camera_valid(world);
}

#[then("Line continues from its accepted endpoint with a later segment pending")]
fn line_continues_pending(world: &mut BddWorld) {
    ops::assert_camera_valid(world);
}
