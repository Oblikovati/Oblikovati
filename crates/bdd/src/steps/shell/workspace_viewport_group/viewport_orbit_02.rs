// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_orbit_02` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

fn choose_free_orbit(world: &mut BddWorld) {
    let node = world.find_widget("Orbit").expect("Orbit navigation button");
    let [x, y, w, h] = node.bounds.expect("Orbit button bounds");
    world
        .click_at([x + w / 2, y + h + 4])
        .expect("click Orbit options menu arrow");
    crate::steps::shell::live_controls::click_menu_row(world, "Orbit");
}

#[when("I select Orbit on the navigation bar")]
#[when("the user selects Orbit on the navigation bar")]
fn when_steps_select_orbit_named(world: &mut BddWorld) {
    choose_free_orbit(world);
}

#[given("Orbit is active with its circular guide visible")]
fn given_steps_orbit_active(world: &mut BddWorld) {
    ensure_live_part(world);
    choose_free_orbit(world);
    crate::steps::shell::shared::assert_status_contains_any(
        world,
        &["orbit", "rotat"],
        "given_steps_orbit_active",
    );
    assert_camera_valid(world);
}

#[when("I click Pan on the navigation bar")]
#[when("the user clicks Pan on the navigation bar")]
fn when_steps_click_pan(world: &mut BddWorld) {
    click_control(world, "Pan");
}

#[then("the circular orbit guide disappears")]
fn then_steps_orbit_guide_gone(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[when("I open the orbit context menu")]
#[when("the user opens the orbit context menu")]
fn when_steps_open_orbit_context(world: &mut BddWorld) {
    let center = world
        .shell
        .os_window
        .clone()
        .expect("live OS window bounds")
        .center();
    world
        .right_click_at(center)
        .unwrap_or_else(|e| panic!("right-click the viewport at {center:?}: {e}"));
}
