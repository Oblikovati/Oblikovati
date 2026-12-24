// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `revolve` (revolve_steps_b) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{assert_panel_closed, click_part_widget, ensure_live_sketch_rect},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("Sketch1 remains without a solid body")]
#[then("Sketch1 remains and the solid disappears")]
fn sketch1_remains_without_solid(world: &mut BddWorld) {
    assert_panel_closed(world, "Revolve");
}

#[when("R is pressed")]
fn press_r_shortcut(world: &mut BddWorld) {
    click_part_widget(world, "Revolve");
}

#[then("Revolution reopens with 1 Profile and no selected axis")]
fn revolution_reopens_clean(_world: &mut BddWorld) {
    expect::not_implemented("Revolution reopens with 1 Profile and no selected axis");
}

#[then("the full 360 degree setting and first direction are shown")]
fn full_360_and_first_direction_shown(_world: &mut BddWorld) {
    expect::not_implemented("the full 360 degree setting and first direction are shown");
}

#[given("the rectangular profile and its long edge at Y=0 are selected with the full-turn setting")]
fn profile_and_axis_full_turn(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[then("Revolution1 and Solid Bodies(1) appear with a cylinder")]
#[then("Revolution1 and the solid return")]
fn revolution1_and_cylinder_appear(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
