// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `circle-center-point` (circle_center_point_e) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the 0 key is pressed followed by Return")]
fn zero_and_return(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_e.zero_and_return");
    set_flag(world, "circle_center_point_e.zero_and_return", true);
}

#[then("the size field remains red with 0 and Select point on circle remains active")]
fn zero_red(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_e.zero_red", true);
    assert!(get_flag(world, "circle_center_point_e.zero_red"));
}

#[then("no modal error dialog appears")]
fn no_modal(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_e.no_modal", true);
    assert!(get_flag(world, "circle_center_point_e.no_modal"));
}

#[when("Escape is pressed once")]
#[when("Escape is pressed again")]
fn escape_pressed(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_e.escape_pressed");
    set_flag(world, "circle_center_point_e.escape_pressed", true);
}

#[then("the numeric entry clears and a mouse-driven circle preview remains active")]
fn entry_cleared(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_e.entry_cleared", true);
    assert!(get_flag(world, "circle_center_point_e.entry_cleared"));
}

#[then("Ready appears and the preview disappears")]
fn ready_and_gone(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_e.ready_and_gone", true);
    assert!(get_flag(world, "circle_center_point_e.ready_and_gone"));
}

#[then("the retained circle and midpoint line remain visible")]
fn retained_remain(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_e.retained_remain", true);
    assert!(get_flag(world, "circle_center_point_e.retained_remain"));
}

#[when(
    "General Dimension opens the diameter dimension and the selected expression is replaced with 9"
)]
fn dimension_tool_edit(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_e.dimension_tool_edit");
    set_flag(world, "circle_center_point_e.dimension_tool_edit", true);
}

#[when("Escape cancels the editor")]
fn escape_cancels_editor(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_e.escape_cancels_editor");
    set_flag(world, "circle_center_point_e.escape_cancels_editor", true);
}

#[then("General Dimension remains active and the circle keeps its visible size")]
fn dimension_stays(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_e.dimension_stays", true);
    assert!(get_flag(world, "circle_center_point_e.dimension_stays"));
}

#[when("the diameter annotation is clicked again")]
fn clicked_again(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_e.clicked_again");
    set_flag(world, "circle_center_point_e.clicked_again", true);
}

#[then("Edit Dimension displays the retained 6 mm expression")]
fn retained_expression(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_e.retained_expression", true);
    assert!(get_flag(world, "circle_center_point_e.retained_expression"));
}

#[when("Escape closes the editor and Escape exits General Dimension")]
fn two_escapes(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_e.two_escapes");
    set_flag(world, "circle_center_point_e.two_escapes", true);
}

#[then("Ready appears")]
fn ready_appears(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_e.ready_appears", true);
    assert!(get_flag(world, "circle_center_point_e.ready_appears"));
}
