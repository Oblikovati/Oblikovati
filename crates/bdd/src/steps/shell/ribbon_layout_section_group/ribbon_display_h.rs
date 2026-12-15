// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part H (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("its command groups remain visible")]
fn wheel_tools_current_groups_remain(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "wheel_tools_current_groups_remain");
}

#[given("the full Tools ribbon is visible")]
#[given("the full Tools ribbon is displayed")]
fn wheel_tools_full_tools(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "wheel_tools_full_tools");
}

#[when("the user scrolls down over the Tools tab")]
fn wheel_tools_wheel_down_on_tools(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "wheel_tools_wheel_down_on_tools");
}

#[then("the full Manage command groups are visible")]
fn wheel_tools_manage_active(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "wheel_tools_manage_active");
}

#[then("Manage becomes the active tab")]
#[then("Manage remains active in tabs-only display")]
fn wheel_tools_manage_tab_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "wheel_tools_manage_tab_selected");
}

#[when("the user scrolls up over the same position on the tab row")]
fn wheel_tools_wheel_up_over_same_tab_position(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "wheel_tools_wheel_up_over_same_tab_position",
    );
}

#[then("the full Tools command groups are visible")]
fn wheel_tools_tools_active(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "wheel_tools_tools_active");
}

#[then("Tools becomes the active tab")]
fn wheel_tools_tools_tab_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "wheel_tools_tools_tab_selected");
}

#[given("no temporary ribbon commands are open")]
#[then("the ribbon remains in tabs-only display without opening temporary commands")]
fn wheel_tools_no_temporary_commands(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "wheel_tools_no_temporary_commands");
}

#[given("the temporary Tools command groups are open")]
fn wheel_tools_temporary_tools_open(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "wheel_tools_temporary_tools_open");
}

#[then("temporary Manage command groups replace the Tools command groups")]
fn wheel_tools_temporary_manage_replaces_tools(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "wheel_tools_temporary_manage_replaces_tools",
    );
}

#[given("a part is active in the MCAD Software with the full 3D Model ribbon displayed")]
fn window_compaction_full_model_part(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "window_compaction_full_model_part");
}

#[given("the narrow window shows Modify as a compact panel button")]
fn window_compaction_narrow_modify(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "window_compaction_narrow_modify");
}

#[given("the temporary Modify panel is open")]
fn window_compaction_open_modify(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "window_compaction_open_modify");
}

#[when("the user maximizes the application window")]
fn window_compaction_maximize_window(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "window_compaction_maximize_window");
}

#[then("the Modify commands are displayed directly in the ribbon")]
fn window_compaction_modify_commands_in_ribbon(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "window_compaction_modify_commands_in_ribbon",
    );
}
