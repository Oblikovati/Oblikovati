// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part G (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the pointer rests over the ribbon display control")]
fn rest_on_control(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("a tooltip identifies the action as Show Full Ribbon")]
fn full_ribbon_tooltip(_world: &mut BddWorld) {
    expect::not_implemented("a tooltip identifies the action as Show Full Ribbon");
}

#[then("the part viewport remains visible")]
fn viewport_visible(_world: &mut BddWorld) {
    expect::not_implemented("the part viewport remains visible");
}

#[given("the 3D Model ribbon is expanded")]
fn model_ribbon_expanded(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the permanent command groups disappear and the ribbon tabs remain visible")]
fn groups_gone(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the full 3D Model command groups are visible")]
fn model_groups_visible_2(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the ribbon returns to tabs-only display")]
fn back_to_tabs_only(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user scrolls down over that tab")]
fn wheel_tools_wheel_down_on_last(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}
