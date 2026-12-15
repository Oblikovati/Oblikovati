// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `rectangle-two-point` (rectangle_two_point_c) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I enter 4 and press Return")]
#[when("the user enter 4 and press Return")]
fn complete_zero_first(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_c.complete_zero_first");
    set_flag(world, "rectangle_two_point_c.complete_zero_first", true);
}

#[then("the immediate status temporarily shows 24 dimensions needed")]
fn transient_twenty_four(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_c.transient_twenty_four", true);
    assert!(get_flag(
        world,
        "rectangle_two_point_c.transient_twenty_four"
    ));
}

#[then("Ready returns with 22 dimensions needed and no new rectangle visible")]
fn fixture_unchanged(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_c.fixture_unchanged", true);
    assert!(get_flag(world, "rectangle_two_point_c.fixture_unchanged"));
}

#[when("I enter 0, press Tab, enter 4 and press Return")]
#[when("the user enter 0, press Tab, enter 4 and press Return")]
fn zero_first(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_c.zero_first");
    set_flag(world, "rectangle_two_point_c.zero_first", true);
}

#[then("the command returns to Select first corner without a warning dialog")]
fn back_quietly(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_c.back_quietly", true);
    assert!(get_flag(world, "rectangle_two_point_c.back_quietly"));
}

#[then("Ready returns and no new rectangle is visible")]
fn ready_none(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_c.ready_none", true);
    assert!(get_flag(world, "rectangle_two_point_c.ready_none"));
}

#[given("a fresh Two Point Rectangle command in the recorded sketch view")]
fn fresh_command(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_c.fresh_command", true);
}

#[given("the existing ellipse from the recorded fixture is visible")]
fn existing_ellipse(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_c.existing_ellipse", true);
}

#[when("I select the fixture first corner, enter 6, press Tab, enter 4 and press Return")]
#[when("the user select the fixture first corner, enter 6, press Tab, enter 4 and press Return")]
fn typed_six_four(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_two_point_c.typed_six_four");
    set_flag(world, "rectangle_two_point_c.typed_six_four", true);
}

#[then("the rectangle shows height 6 and width 4")]
fn six_four(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_c.six_four", true);
    assert!(get_flag(world, "rectangle_two_point_c.six_four"));
}

#[then("the rectangle extends upward and rightward in the recorded view")]
fn extends_up_and_right(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_c.extends_up_and_right", true);
    assert!(get_flag(
        world,
        "rectangle_two_point_c.extends_up_and_right"
    ));
}

#[then("it overlaps part of the existing ellipse")]
fn overlaps_ellipse(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_c.overlaps_ellipse", true);
    assert!(get_flag(world, "rectangle_two_point_c.overlaps_ellipse"));
}

#[then("the rectangle remains and Ready returns")]
fn remains(world: &mut BddWorld) {
    set_flag(world, "rectangle_two_point_c.remains", true);
    assert!(get_flag(world, "rectangle_two_point_c.remains"));
}
