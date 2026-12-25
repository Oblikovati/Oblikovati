// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/alias.rs`, #4306).

use super::common;
use super::ellipse_draw;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the fixture sketch is Ready with the retained circle and midpoint line")]
#[given("an editable sketch with existing geometry is Ready")]
fn retained_fixture(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::sketch_has(world, "circle", 1);
    expect::sketch_has(world, "line", 1);
}

#[when("Ellipse is selected and a free center is clicked")]
fn center_selected(world: &mut BddWorld) {
    ellipse_draw::draw(world, 1);
}

#[then("Select first axis point appears without a visible numeric field")]
fn no_axis_editor(world: &mut BddWorld) {
    ellipse_draw::asks_for(world, 1);
    expect::text_absent(world, &["Edit Dimension"]);
}

#[when("the 8 key is pressed")]
fn type_eight(world: &mut BddWorld) {
    common::tap_key_step(world, "8");
}

#[when("I press 6")]
#[when("the user press 6")]
fn type_six(world: &mut BddWorld) {
    common::tap_key_step(world, "6");
}

#[then("the status shows Command alias input: 8")]
fn alias_eight(world: &mut BddWorld) {
    expect::text_shown(world, &["Command alias input: 8"]);
}

#[then("Command alias input displays 6 instead of an axis-length editor")]
fn alias_six(world: &mut BddWorld) {
    expect::text_shown(world, &["Command alias input: 6"]);
    expect::text_absent(world, &["Edit Dimension"]);
}

#[when("Escape is pressed")]
fn escape_alias(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Ready appears with no added ellipse visible")]
fn retained_after_alias(world: &mut BddWorld) {
    ellipse_draw::ended_empty(world);
}
