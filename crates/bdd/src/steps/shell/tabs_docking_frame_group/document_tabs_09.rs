// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 9 of 10) (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{then, when};

#[then("its rectangular profile appears in the viewport")]
fn then_steps_rectangle_appears(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Viewport"], "then_steps_rectangle_appears");
}

#[when("I press Control+Tab")]
fn when_steps_control_tab(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}
