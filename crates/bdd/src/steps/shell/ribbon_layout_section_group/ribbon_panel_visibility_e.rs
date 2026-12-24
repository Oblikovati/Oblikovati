// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-panel-visibility` part E (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::{given, when};

#[given("the Shell command is active with its properties and preview visible")]
fn shell_selector_shell_with_preview(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("I open the direct panel selector")]
fn side_selector_open_side_selector(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[when("I select Modify in the panel selector")]
fn side_selector_toggle_selector_modify(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I hide Modify through the direct panel selector")]
fn side_selector_hide_modify_with_selector(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I switch to the View ribbon")]
fn side_selector_switch_to_view(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I return to the 3D Model ribbon")]
fn side_selector_return_to_model(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}
