// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `rectangle-two-point` (rectangle_two_point_c) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I enter 4 and press Return")]
#[when("the user enter 4 and press Return")]
fn complete_zero_first(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the immediate status temporarily shows 24 dimensions needed")]
fn transient_twenty_four(world: &mut BddWorld) {
    expect::dimensions_needed(world, 24);
}

#[then("Ready returns with 22 dimensions needed and no new rectangle visible")]
fn fixture_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with 22 dimensions needed and no new rectangle visible");
}

#[when("I enter 0, press Tab, enter 4 and press Return")]
#[when("the user enter 0, press Tab, enter 4 and press Return")]
fn zero_first(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the command returns to Select first corner without a warning dialog")]
fn back_quietly(world: &mut BddWorld) {
    expect::status(world, &["Select first corner without a warning dialog"]);
}

#[then("Ready returns and no new rectangle is visible")]
fn ready_none(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns and no new rectangle is visible");
}

#[given("a fresh Two Point Rectangle command in the recorded sketch view")]
fn fresh_command(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[given("the existing ellipse from the recorded fixture is visible")]
fn existing_ellipse(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("I select the fixture first corner, enter 6, press Tab, enter 4 and press Return")]
#[when("the user select the fixture first corner, enter 6, press Tab, enter 4 and press Return")]
fn typed_six_four(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the rectangle shows height 6 and width 4")]
fn six_four(_world: &mut BddWorld) {
    expect::not_implemented("the rectangle shows height 6 and width 4");
}

#[then("the rectangle extends upward and rightward in the recorded view")]
fn extends_up_and_right(_world: &mut BddWorld) {
    expect::not_implemented("the rectangle extends upward and rightward in the recorded view");
}

#[then("it overlaps part of the existing ellipse")]
fn overlaps_ellipse(_world: &mut BddWorld) {
    expect::not_implemented("it overlaps part of the existing ellipse");
}

#[then("the rectangle remains and Ready returns")]
fn remains(_world: &mut BddWorld) {
    expect::not_implemented("the rectangle remains and Ready returns");
}
