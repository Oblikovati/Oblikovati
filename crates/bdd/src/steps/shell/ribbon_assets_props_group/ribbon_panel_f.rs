// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_f` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("an additional command area opens below the panel over the viewport")]
fn additional_below(_world: &mut BddWorld) {
    expect::not_implemented("an additional command area opens below the panel over the viewport");
}

#[then("the solid bodies and model browser remain visible")]
fn solid_and_browser(_world: &mut BddWorld) {
    expect::not_implemented("the solid bodies and model browser remain visible");
}

#[given("the 3D Model Modify panel is expanded with its pin control unselected")]
fn opened_unpinned(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("I select the pin control")]
#[when("I select the pin control again")]
fn toggle_pin(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the Modify additional-command area opens")]
fn pinned_visible(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the additional command area is no longer open")]
fn area_closed(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the Modify additional-command area is unpinned and closed")]
fn modify_starts_unpinned(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}
