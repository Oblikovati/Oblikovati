// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/alias.rs`, #4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the fixture sketch is Ready with the retained circle and midpoint line")]
#[given("an editable sketch with existing geometry is Ready")]
fn retained_fixture(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[when("Ellipse is selected and a free center is clicked")]
fn center_selected(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[then("Select first axis point appears without a visible numeric field")]
fn no_axis_editor(_world: &mut BddWorld) {
    expect::not_implemented("Select first axis point appears without a visible numeric field");
}

#[when("the 8 key is pressed")]
fn type_eight(world: &mut BddWorld) {
    common::solve_active(world);
}

#[when("I press 6")]
#[when("the user press 6")]
fn type_six(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the status shows Command alias input: 8")]
fn alias_eight(_world: &mut BddWorld) {
    expect::not_implemented("the status shows Command alias input: 8");
}

#[then("Command alias input displays 6 instead of an axis-length editor")]
fn alias_six(_world: &mut BddWorld) {
    expect::not_implemented("Command alias input displays 6 instead of an axis-length editor");
}

#[when("Escape is pressed")]
fn escape_alias(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Ready appears with no added ellipse visible")]
fn retained_after_alias(_world: &mut BddWorld) {
    expect::not_implemented("Ready appears with no added ellipse visible");
}
