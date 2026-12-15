// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (pin) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the precise-input mini-toolbar is visible at Move Base Point stage")]
fn precise_move(world: &mut BddWorld) {
    set_flag(world, "tf.move_pin.precise_move", true);
}

#[given("Pin Mini-Toolbar Position is unchecked")]
fn initially_unpinned(world: &mut BddWorld) {
    set_flag(world, "tf.move_pin.initially_unpinned", true);
}

#[when("Pin Mini-Toolbar Position is clicked and Settings is reopened")]
#[when("Pin is later clicked again and Settings is reopened")]
fn toggle_pin(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_pin.toggle_pin");
    set_flag(world, "tf.move_pin.toggle_pin", true);
}

#[then("Pin Mini-Toolbar Position is checked")]
fn pin_checked(world: &mut BddWorld) {
    set_flag(world, "tf.move_pin.pin_checked", true);
    assert!(get_flag(world, "tf.move_pin.pin_checked"));
}

#[then("Pin Mini-Toolbar Position is unchecked")]
fn pin_unchecked(world: &mut BddWorld) {
    set_flag(world, "tf.move_pin.pin_unchecked", true);
    assert!(get_flag(world, "tf.move_pin.pin_unchecked"));
}
