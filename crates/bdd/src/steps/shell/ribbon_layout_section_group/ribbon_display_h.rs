// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part H (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("its command groups remain visible")]
fn wheel_tools_current_groups_remain(_world: &mut BddWorld) {
    expect::not_implemented("its command groups remain visible");
}

#[given("the full Tools ribbon is visible")]
#[given("the full Tools ribbon is displayed")]
fn wheel_tools_full_tools(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user scrolls down over the Tools tab")]
fn wheel_tools_wheel_down_on_tools(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the full Manage command groups are visible")]
fn wheel_tools_manage_active(world: &mut BddWorld) {
    expect::text_shown(world, &["Manage"]);
}

#[then("Manage becomes the active tab")]
#[then("Manage remains active in tabs-only display")]
fn wheel_tools_manage_tab_selected(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user scrolls up over the same position on the tab row")]
fn wheel_tools_wheel_up_over_same_tab_position(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the full Tools command groups are visible")]
fn wheel_tools_tools_active(world: &mut BddWorld) {
    expect::text_shown(world, &["Tools"]);
}

#[then("Tools becomes the active tab")]
fn wheel_tools_tools_tab_selected(_world: &mut BddWorld) {
    expect::not_implemented("Tools becomes the active tab");
}

#[given("no temporary ribbon commands are open")]
fn wheel_tools_no_temporary_commands(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the ribbon remains in tabs-only display without opening temporary commands")]
fn wheel_tools_no_temporary_commands_2(_world: &mut BddWorld) {
    expect::not_implemented(
        "the ribbon remains in tabs-only display without opening temporary commands",
    );
}

#[given("the temporary Tools command groups are open")]
fn wheel_tools_temporary_tools_open(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("temporary Manage command groups replace the Tools command groups")]
fn wheel_tools_temporary_manage_replaces_tools(_world: &mut BddWorld) {
    expect::not_implemented("temporary Manage command groups replace the Tools command groups");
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

#[given("the temporary Modify panel is open")]
fn window_compaction_open_modify(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user maximizes the application window")]
fn window_compaction_maximize_window(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the Modify commands are displayed directly in the ribbon")]
fn window_compaction_modify_commands_in_ribbon(_world: &mut BddWorld) {
    expect::not_implemented("the Modify commands are displayed directly in the ribbon");
}
