// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `revolve` (revolve_steps_b) Cucumber steps (#4305, #4425).

use super::revolve_core::{ANGLE, DIRECTION, SOLID, cylinder_share, select_axis};
use crate::{
    KEYSYM_SHIFT_L,
    steps::{expect, part::panel},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("Sketch1 remains without a solid body")]
#[then("Sketch1 remains and the solid disappears")]
fn sketch1_remains_without_solid(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch1"], true);
    expect::browser_rows(world, &[SOLID], false);
    expect::solid_count(world, 0);
}

#[when("R is pressed")]
fn press_r_shortcut(world: &mut BddWorld) {
    // The router has no key without a modifier; a capital letter is the key of the command, as for
    // Free Move. A small letter starts an alias in the Command Window.
    let pressed = world.key_combo(&[KEYSYM_SHIFT_L], u32::from(b'r'));
    pressed.expect("press the capital R");
}

#[then("Revolution reopens with 1 Profile and no selected axis")]
fn revolution_reopens_clean(world: &mut BddWorld) {
    expect::field_value(world, "Profile", "1/1");
    expect::field_value(world, "Axis", "0/1");
}

#[then("the full 360 degree setting and first direction are shown")]
fn full_360_and_first_direction_shown(world: &mut BddWorld) {
    panel::field_holds(world, ANGLE, "360 deg");
    panel::field_holds(world, DIRECTION, "Default");
}

#[given("the rectangular profile and its long edge at Y=0 are selected with the full-turn setting")]
fn profile_and_axis_full_turn(world: &mut BddWorld) {
    select_axis(world);
    panel::field_holds(world, ANGLE, "360 deg");
}

#[then("Revolution1 and Solid Bodies(1) appear with a cylinder")]
#[then("Revolution1 and the solid return")]
fn revolution1_and_cylinder_appear(world: &mut BddWorld) {
    expect::browser_rows(world, &[SOLID, "Solid Bodies(1)"], true);
    panel::healthy(world, SOLID);
    cylinder_share(world, 1.0);
}
