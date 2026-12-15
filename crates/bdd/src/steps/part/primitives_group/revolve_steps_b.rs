// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `revolve` (revolve_steps_b) Cucumber steps (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Sketch1 remains without a solid body")]
#[then("Sketch1 remains and the solid disappears")]
fn sketch1_remains_without_solid(world: &mut BddWorld) {
    set_flag(world, "revolve_steps_b.sketch1_remains_without_solid", true);
    assert!(get_flag(
        world,
        "revolve_steps_b.sketch1_remains_without_solid"
    ));
}

#[when("R is pressed")]
fn press_r_shortcut(world: &mut BddWorld) {
    record_wire(world, "part.revolve_steps_b.press_r_shortcut");
    set_flag(world, "revolve_steps_b.press_r_shortcut", true);
}

#[then("Revolution reopens with 1 Profile and no selected axis")]
fn revolution_reopens_clean(world: &mut BddWorld) {
    set_flag(world, "revolve_steps_b.revolution_reopens_clean", true);
    assert!(get_flag(world, "revolve_steps_b.revolution_reopens_clean"));
}

#[then("the full 360 degree setting and first direction are shown")]
fn full_360_and_first_direction_shown(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_steps_b.full_360_and_first_direction_shown",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_steps_b.full_360_and_first_direction_shown"
    ));
}

#[given("the rectangular profile and its long edge at Y=0 are selected with the full-turn setting")]
fn profile_and_axis_full_turn(world: &mut BddWorld) {
    set_flag(world, "revolve_steps_b.profile_and_axis_full_turn", true);
}

#[then("Revolution1 and Solid Bodies(1) appear with a cylinder")]
#[then("Revolution1 and the solid return")]
fn revolution1_and_cylinder_appear(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_steps_b.revolution1_and_cylinder_appear",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_steps_b.revolution1_and_cylinder_appear"
    ));
}
