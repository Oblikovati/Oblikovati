// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/dimension_lifecycle.rs`, #4306).

use super::super::dimensions_group::annotation;
use super::super::dimensions_group::round_tool;
use super::super::pick;
use super::common;
use super::ellipse_draw::{self, Radius};
use crate::steps::{assembly::helpers::right_click_browser_row, expect};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the recorded ellipse has major-radius annotation 8 and minor radius approximately 2.979 mm"
)]
fn recorded_ellipse(world: &mut BddWorld) {
    expect::sketch_has(world, "ellipse", 1);
    annotation::shown(world, &["8"]);
}

#[when("General Dimension selects its curve and places the vertical center-to-axis dimension")]
fn place_minor(world: &mut BddWorld) {
    ellipse_draw::place_size(world, ellipse_draw::MAJOR_8, Radius::Minor);
}

#[then("the minor-radius editor opens with 2.9788523 mm selected")]
fn editor_shows_minor(world: &mut BddWorld) {
    expect::field_value(world, "Value", "2.9788523 mm");
}

#[when("4 is entered and Escape cancels the editor")]
fn cancel_value(world: &mut BddWorld) {
    round_tool::type_keys(world, "4");
    annotation::escape(world, 1);
}

#[then("the placed dimension remains annotated 2.979")]
fn annotation_retained(world: &mut BddWorld) {
    round_tool::asks_for_geometry(world);
    annotation::shown(world, &["8", "2.979"]);
}

#[when("its annotation is reopened")]
fn reopen(world: &mut BddWorld) {
    // The texts are 5 mm apart. In the view of the full ellipse the "8" covers a part of this one,
    // and a click there asks which of the two the user wants.
    pick::look_at_area(world, [0.52, 1.76], 1.5);
    annotation::click(world, "2.979");
}

#[then("the editor retains expression 2.9788523 mm")]
fn retained_expression(world: &mut BddWorld) {
    expect::field_value(world, "Value", "2.9788523 mm");
}

#[given("the reopened minor-radius expression is selected")]
fn reopened_minor(world: &mut BddWorld) {
    expect::field_value(world, "Value", "2.9788523 mm");
}

#[given("the user places the minor-radius dimension at 2.9788523 mm and opens its editor")]
fn place_recorded_minor(world: &mut BddWorld) {
    ellipse_draw::place_size(world, ellipse_draw::MAJOR_8, Radius::Minor);
}

#[when("4 is entered and Return accepts it")]
fn accept_minor(world: &mut BddWorld) {
    annotation::type_value(world, "4");
}

#[then("the ellipse grows vertically and its vertical annotation becomes 4")]
fn minor_changed(world: &mut BddWorld) {
    annotation::shown(world, &["4"]);
    annotation::absent(world, "2.979");
    round_tool::leave(world);
    ellipse_draw::has_shape(world, ellipse_draw::BOTH_8_4);
    annotation::start_tool(world);
}

#[then("its horizontal annotation remains 8")]
fn major_retained(world: &mut BddWorld) {
    expect::label_shown(world, "8");
}

#[when("Escape exits General Dimension")]
fn exit_dimension(world: &mut BddWorld) {
    round_tool::leave(world);
}

#[then("the edited ellipse remains visible")]
fn ellipse_remains(world: &mut BddWorld) {
    ellipse_draw::has_shape(world, ellipse_draw::BOTH_8_4);
}

#[given("the recorded ellipse has a driving minor-radius dimension storing 4 mm")]
fn dimensioned_ellipse(world: &mut BddWorld) {
    annotation::shown(world, &["8", "4"]);
}

#[when(
    "General Dimension opens the minor-radius dimension and 0 followed by Return attempts an edit"
)]
fn reject_zero(world: &mut BddWorld) {
    round_tool::reopen(world, "4");
    round_tool::type_keys(world, "0");
    common::tap_key_step(world, "Return");
}

#[when("Cancel dismisses the failure window")]
fn dismiss_refusal(world: &mut BddWorld) {
    common::click_ui(world, "Cancel");
}

#[then("General Dimension remains active with annotations 8 and 4 visible")]
fn dimensions_remain(world: &mut BddWorld) {
    round_tool::asks_for_geometry(world);
    annotation::shown(world, &["8", "4"]);
}

#[when("the minor-radius dimension is reopened")]
fn reopen_minor(world: &mut BddWorld) {
    annotation::click(world, "4");
}

#[then("its stored expression is 4 mm")]
fn retained_minor_value(world: &mut BddWorld) {
    expect::field_value(world, "Value", "4 mm");
}

#[when("Escape closes the editor and another Escape exits the command")]
fn close_dimension_command(world: &mut BddWorld) {
    annotation::escape(world, 2);
}

#[then("Ready appears and the ellipse remains visible")]
fn ready_with_ellipse(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::sketch_has(world, "ellipse", 1);
}

#[given("the fixture sketch contains the ellipse with annotations 8 and 4")]
fn visible_dimensioned_ellipse(world: &mut BddWorld) {
    annotation::shown(world, &["8", "4"]);
}

#[when("Finish Sketch returns to 3D Model")]
fn finish_dimensioned_sketch(world: &mut BddWorld) {
    common::click_ui(world, "Finish Sketch");
    expect::text_absent(world, &["Finish Sketch"]);
}

#[then("the ellipse and its dimension annotations remain visible in the oblique view")]
fn dimensions_after_finish(world: &mut BddWorld) {
    annotation::shown(world, &["8", "4"]);
    expect::text_absent(world, &["Finish Sketch"]);
}

#[when("the sketch is right-clicked in the browser")]
fn open_sketch_menu(world: &mut BddWorld) {
    right_click_browser_row(world, "Sketch1");
}

#[then("Edit Sketch is available and Visibility and Dimension Visibility are checked")]
fn sketch_menu_state(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Edit Sketch"], true);
    expect::widget_checked(world, &["Visibility", "Dimension Visibility"], true);
}

#[when("Edit Sketch is selected")]
fn reopen_dimensioned_sketch(world: &mut BddWorld) {
    common::click_ui(world, "Edit Sketch");
}

#[then("the editable sketch returns in Right view with the ellipse and annotations 8 and 4")]
fn ellipse_after_reopen(world: &mut BddWorld) {
    expect::text_shown(world, &["Finish Sketch"]);
    expect::standard_view(world, "right");
    expect::sketch_has(world, "ellipse", 1);
    annotation::shown(world, &["8", "4"]);
}
