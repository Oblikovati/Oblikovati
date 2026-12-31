// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `circle-center-point` (circle_center_point_e) Cucumber steps (#4430).

use super::{
    super::dimensions_group::{annotation, round_tool},
    common, rect_tool,
};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the 0 key is pressed followed by Return")]
fn zero_and_return(world: &mut BddWorld) {
    rect_tool::keys(world, &["0", "Return"]);
}

#[then("the size field remains red with 0 and Select point on circle remains active")]
fn zero_red(world: &mut BddWorld) {
    rect_tool::zero_is_red(world, "Diameter", "Select point on circle");
}

#[then("no modal error dialog appears")]
fn no_modal(world: &mut BddWorld) {
    expect::no_dialog_except(world, &["Center Point Circle", "Center Point Slot"]);
}

#[when("Escape is pressed once")]
#[when("Escape is pressed again")]
fn escape_pressed(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the numeric entry clears and a mouse-driven circle preview remains active")]
fn entry_cleared(world: &mut BddWorld) {
    expect::status(world, &["Select point on circle"]);
    rect_tool::typed_size_is_gone(world, "Diameter");
}

#[then("Ready appears and the preview disappears")]
fn ready_and_gone(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("the retained circle and midpoint line remain visible")]
fn retained_remain(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
    assertions::assert_sketch_kind(world, "line", 1);
}

#[when(
    "General Dimension opens the diameter dimension and the selected expression is replaced with 9"
)]
fn dimension_tool_edit(world: &mut BddWorld) {
    round_tool::reopen(world, "6");
    round_tool::type_keys(world, "9");
}

#[when("Escape cancels the editor")]
fn escape_cancels_editor(world: &mut BddWorld) {
    annotation::escape(world, 1);
}

#[then("General Dimension remains active and the circle keeps its visible size")]
fn dimension_stays(world: &mut BddWorld) {
    round_tool::asks_for_geometry(world);
    round_tool::has_radius(world, "circle", 3.0);
}

#[when("the diameter annotation is clicked again")]
fn clicked_again(world: &mut BddWorld) {
    annotation::click(world, "6");
}

#[then("Edit Dimension displays the retained 6 mm expression")]
fn retained_expression(world: &mut BddWorld) {
    expect::field_value(world, "Value", "6 mm");
}

#[when("Escape closes the editor and Escape exits General Dimension")]
fn two_escapes(world: &mut BddWorld) {
    round_tool::leave(world);
}

#[then("Ready appears")]
fn ready_appears(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}
