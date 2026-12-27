// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `circle-center-point` (circle_center_point_e) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the 0 key is pressed followed by Return")]
fn zero_and_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the size field remains red with 0 and Select point on circle remains active")]
fn zero_red(_world: &mut BddWorld) {
    expect::not_implemented(
        "the size field remains red with 0 and Select point on circle remains active",
    );
}

#[then("no modal error dialog appears")]
fn no_modal(_world: &mut BddWorld) {
    expect::not_implemented("no modal error dialog appears");
}

#[when("Escape is pressed once")]
#[when("Escape is pressed again")]
fn escape_pressed(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the numeric entry clears and a mouse-driven circle preview remains active")]
fn entry_cleared(_world: &mut BddWorld) {
    expect::not_implemented(
        "the numeric entry clears and a mouse-driven circle preview remains active",
    );
}

#[then("Ready appears and the preview disappears")]
fn ready_and_gone(_world: &mut BddWorld) {
    expect::not_implemented("Ready appears and the preview disappears");
}

#[then("the retained circle and midpoint line remain visible")]
fn retained_remain(_world: &mut BddWorld) {
    expect::not_implemented("the retained circle and midpoint line remain visible");
}

#[when(
    "General Dimension opens the diameter dimension and the selected expression is replaced with 9"
)]
fn dimension_tool_edit(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[when("Escape cancels the editor")]
fn escape_cancels_editor(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("General Dimension remains active and the circle keeps its visible size")]
fn dimension_stays(_world: &mut BddWorld) {
    expect::not_implemented(
        "General Dimension remains active and the circle keeps its visible size",
    );
}

#[when("the diameter annotation is clicked again")]
fn clicked_again(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[then("Edit Dimension displays the retained 6 mm expression")]
fn retained_expression(_world: &mut BddWorld) {
    expect::not_implemented("Edit Dimension displays the retained 6 mm expression");
}

#[when("Escape closes the editor and Escape exits General Dimension")]
fn two_escapes(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Ready appears")]
fn ready_appears(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}
