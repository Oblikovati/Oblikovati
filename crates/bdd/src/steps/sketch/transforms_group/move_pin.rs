// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (pin) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the precise-input mini-toolbar is visible at Move Base Point stage")]
fn precise_move(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Pin Mini-Toolbar Position is unchecked")]
fn initially_unpinned(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Pin Mini-Toolbar Position is clicked and Settings is reopened")]
#[when("Pin is later clicked again and Settings is reopened")]
fn toggle_pin(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[then("Pin Mini-Toolbar Position is checked")]
fn pin_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Pin Mini-Toolbar Position"], true);
}

#[then("Pin Mini-Toolbar Position is unchecked")]
fn pin_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Pin Mini-Toolbar Position"], false);
}
