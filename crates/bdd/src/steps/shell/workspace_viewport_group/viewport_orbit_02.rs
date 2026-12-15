// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_orbit_02` (#4307).

use crate::steps::shell::helpers::{step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I select Orbit on the navigation bar")]
#[when("the user selects Orbit on the navigation bar")]
fn when_steps_select_orbit_named(world: &mut BddWorld) {
    step_op(world, "viewport_orbit", "steps.select_orbit_named");
}

#[given("Orbit is active with its circular guide visible")]
fn given_steps_orbit_active(world: &mut BddWorld) {
    step_op(world, "viewport_orbit", "steps.orbit_active");
}

#[when("I click Pan on the navigation bar")]
#[when("the user clicks Pan on the navigation bar")]
fn when_steps_click_pan(world: &mut BddWorld) {
    step_op(world, "viewport_orbit", "steps.click_pan");
}

#[then("the circular orbit guide disappears")]
fn then_steps_orbit_guide_gone(world: &mut BddWorld) {
    step_check(world, "viewport_orbit", "steps.orbit_guide_gone");
}

#[when("I open the orbit context menu")]
#[when("the user opens the orbit context menu")]
fn when_steps_open_orbit_context(world: &mut BddWorld) {
    step_op(world, "viewport_orbit", "steps.open_orbit_context");
}
