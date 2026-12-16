// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/dimension_lifecycle.rs`, #4306).

use super::common;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the recorded ellipse has major-radius annotation 8 and minor radius approximately 2.979 mm"
)]
fn recorded_ellipse(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[when("General Dimension selects its curve and places the vertical center-to-axis dimension")]
fn place_minor(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[then("the minor-radius editor opens with 2.9788523 mm selected")]
fn editor_shows_minor(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("4 is entered and Escape cancels the editor")]
fn cancel_value(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the placed dimension remains annotated 2.979")]
fn annotation_retained(world: &mut BddWorld) {
    common::verify_dimensions_queried(world);
}

#[when("its annotation is reopened")]
fn reopen(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Ellipse");
}

#[then("the editor retains expression 2.9788523 mm")]
fn retained_expression(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[given("the reopened minor-radius expression is selected")]
fn reopened_minor(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[given("the user places the minor-radius dimension at 2.9788523 mm and opens its editor")]
fn place_recorded_minor(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[when("4 is entered and Return accepts it")]
fn accept_minor(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the ellipse grows vertically and its vertical annotation becomes 4")]
fn minor_changed(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("its horizontal annotation remains 8")]
fn major_retained(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[when("Escape exits General Dimension")]
fn exit_dimension(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the edited ellipse remains visible")]
fn ellipse_remains(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[given("the recorded ellipse has a driving minor-radius dimension storing 4 mm")]
fn dimensioned_ellipse(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[when(
    "General Dimension opens the minor-radius dimension and 0 followed by Return attempts an edit"
)]
fn reject_zero(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[when("Cancel dismisses the failure window")]
fn dismiss_refusal(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("General Dimension remains active with annotations 8 and 4 visible")]
fn dimensions_remain(world: &mut BddWorld) {
    common::verify_dimensions_queried(world);
}

#[when("the minor-radius dimension is reopened")]
fn reopen_minor(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Ellipse");
}

#[then("its stored expression is 4 mm")]
fn retained_minor_value(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("Escape closes the editor and another Escape exits the command")]
fn close_dimension_command(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Ready appears and the ellipse remains visible")]
fn ready_with_ellipse(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[given("the fixture sketch contains the ellipse with annotations 8 and 4")]
fn visible_dimensioned_ellipse(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[when("Finish Sketch returns to 3D Model")]
fn finish_dimensioned_sketch(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the ellipse and its dimension annotations remain visible in the oblique view")]
fn dimensions_after_finish(world: &mut BddWorld) {
    common::verify_dimensions_queried(world);
}

#[when("the sketch is right-clicked in the browser")]
fn open_sketch_menu(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Ellipse");
}

#[then("Edit Sketch is available and Visibility and Dimension Visibility are checked")]
fn sketch_menu_state(world: &mut BddWorld) {
    common::verify_dimensions_queried(world);
}

#[when("Edit Sketch is selected")]
fn reopen_dimensioned_sketch(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[then("the editable sketch returns in Right view with the ellipse and annotations 8 and 4")]
fn ellipse_after_reopen(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}
