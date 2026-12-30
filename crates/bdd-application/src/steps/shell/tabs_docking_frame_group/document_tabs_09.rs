// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 9 of 10) (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::when;

#[when("I press Control+Tab")]
fn when_steps_control_tab(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}
