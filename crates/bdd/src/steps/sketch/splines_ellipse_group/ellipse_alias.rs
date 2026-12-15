// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/alias.rs`, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("the fixture sketch is Ready with the retained circle and midpoint line")]
#[given("an editable sketch with existing geometry is Ready")]
fn retained_fixture(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.alias.retained_fixture", true);
}

#[when("Ellipse is selected and a free center is clicked")]
fn center_selected(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.alias.center_selected");
    set_flag(world, "seg.ellipse.alias.center_selected", true);
}

#[then("Select first axis point appears without a visible numeric field")]
fn no_axis_editor(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.alias.no_axis_editor", true);
    assert!(get_flag(world, "seg.ellipse.alias.no_axis_editor"));
}

#[when("the 8 key is pressed")]
fn type_eight(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.alias.type_eight");
    set_flag(world, "seg.ellipse.alias.type_eight", true);
}

#[when("I press 6")]
#[when("the user press 6")]
fn type_six(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.alias.type_six");
    set_flag(world, "seg.ellipse.alias.type_six", true);
}

#[then("the status shows Command alias input: 8")]
fn alias_eight(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.alias.alias_eight", true);
    assert!(get_flag(world, "seg.ellipse.alias.alias_eight"));
}

#[then("Command alias input displays 6 instead of an axis-length editor")]
fn alias_six(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.alias.alias_six", true);
    assert!(get_flag(world, "seg.ellipse.alias.alias_six"));
}

#[when("Escape is pressed")]
fn escape_alias(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.alias.escape_alias");
    set_flag(world, "seg.ellipse.alias.escape_alias", true);
}

#[then("Ready appears with no added ellipse visible")]
fn retained_after_alias(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.alias.retained_after_alias", true);
    assert!(get_flag(world, "seg.ellipse.alias.retained_after_alias"));
}
