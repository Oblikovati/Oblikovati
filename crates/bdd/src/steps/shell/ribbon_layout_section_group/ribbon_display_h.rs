// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part H (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("no temporary ribbon commands are open")]
fn wheel_tools_no_temporary_commands(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("a part is active in the MCAD Software with the full 3D Model ribbon displayed")]
fn window_compaction_full_model_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the narrow window shows Modify as a compact panel button")]
fn window_compaction_narrow_modify(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[when("the user maximizes the application window")]
fn window_compaction_maximize_window(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the Modify commands are displayed directly in the ribbon")]
fn window_compaction_modify_commands_in_ribbon(_world: &mut BddWorld) {
    expect::not_implemented("the Modify commands are displayed directly in the ribbon");
}
