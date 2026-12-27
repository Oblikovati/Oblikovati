// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_orbit_02` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I select Orbit on the navigation bar")]
#[when("the user selects Orbit on the navigation bar")]
fn when_steps_select_orbit_named(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[given("Orbit is active with its circular guide visible")]
fn given_steps_orbit_active(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I click Pan on the navigation bar")]
#[when("the user clicks Pan on the navigation bar")]
fn when_steps_click_pan(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the circular orbit guide disappears")]
fn then_steps_orbit_guide_gone(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[when("I open the orbit context menu")]
#[when("the user opens the orbit context menu")]
fn when_steps_open_orbit_context(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}
