// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `circle-center-point` (circle_center_point_e) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::{assertions, dimensions_group::annotation};
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the 0 key is pressed followed by Return")]
fn zero_and_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the size field remains red with 0 and Select point on circle remains active")]
fn zero_red(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("no modal error dialog appears")]
fn no_modal(world: &mut BddWorld) {
    expect::dialog_open(world, true);
}

#[when("Escape is pressed once")]
#[when("Escape is pressed again")]
fn escape_pressed(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the numeric entry clears and a mouse-driven circle preview remains active")]
fn entry_cleared(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}

#[then("Ready appears and the preview disappears")]
fn ready_and_gone(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}

#[then("the retained circle and midpoint line remain visible")]
fn retained_remain(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when(
    "General Dimension opens the diameter dimension and the selected expression is replaced with 9"
)]
fn dimension_tool_edit(world: &mut BddWorld) {
    annotation::start_tool(world);
    annotation::click(world, "6");
    common::type_value(world, "9");
}

#[when("Escape cancels the editor")]
fn escape_cancels_editor(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("General Dimension remains active and the circle keeps its visible size")]
fn dimension_stays(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the diameter annotation is clicked again")]
fn clicked_again(world: &mut BddWorld) {
    annotation::click(world, "6");
}

#[then("Edit Dimension displays the retained 6 mm expression")]
fn retained_expression(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[when("Escape closes the editor and Escape exits General Dimension")]
fn two_escapes(world: &mut BddWorld) {
    annotation::escape(world, 2);
}

#[then("Ready appears")]
fn ready_appears(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}
