// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part D (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the Measure panel opens over the workspace")]
#[then("the Measure panel remains open")]
fn measure_measure_open(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "measure_measure_open");
}

#[when("the user selects the View tab")]
fn measure_select_view(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "measure_select_view");
}

#[then("the View ribbon command groups are displayed")]
#[then("the View ribbon remains visible")]
fn measure_view_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "measure_view_visible");
}

#[when("the user selects Done in the Measure panel")]
fn measure_finish_measure(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "measure_finish_measure");
}

#[then("the Measure panel closes")]
fn measure_measure_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "measure_measure_closed");
}

#[given("the Tools ribbon is expanded")]
fn mode_policy_tools_expanded(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "mode_policy_tools_expanded");
}

#[given("Minimize to Tabs is the selected ribbon display policy")]
fn mode_policy_tabs_policy_with_full_ribbon(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "mode_policy_tabs_policy_with_full_ribbon",
    );
}

#[when("the user opens the ribbon display policy menu")]
fn mode_policy_open_policy_menu(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "mode_policy_open_policy_menu");
}

#[then("Minimize to Tabs is marked as selected")]
fn mode_policy_tabs_policy_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "mode_policy_tabs_policy_selected");
}

#[then("Minimize to Panel Titles, Minimize to Panel Buttons and Cycle Through All are listed")]
fn mode_policy_other_policies_listed(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "mode_policy_other_policies_listed");
}

#[then("the full Tools ribbon remains visible")]
fn mode_policy_full_tools_remains(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "mode_policy_full_tools_remains");
}

#[then("the menu closes without changing the display policy")]
fn mode_policy_policy_remains_selected(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "mode_policy_policy_remains_selected",
    );
}

#[then("the Tools command groups are reduced to a narrow strip of titles")]
#[then("the Tools ribbon displays the group-title strip")]
fn mode_policy_tools_title_strip(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "mode_policy_tools_title_strip");
}

#[then("the Tools command groups appear as compact buttons")]
fn mode_policy_tools_compact_buttons(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "mode_policy_tools_compact_buttons");
}

#[then("the display menu closes and the group-title strip remains")]
#[then("the display menu closes and the compact buttons remain")]
fn mode_policy_compact_tools_remains(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "mode_policy_compact_tools_remains");
}

#[given("a part is active in the MCAD Software with the full Manage ribbon visible")]
fn overflow_part_on_manage(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "overflow_part_on_manage");
}

#[given("a part is active in the MCAD Software with the full ribbon displayed")]
fn overflow_part_with_full_ribbon(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "overflow_part_with_full_ribbon");
}

#[given("View is active but outside the visible tab row because the window is narrow")]
fn overflow_active_view_in_overflow(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "overflow_active_view_in_overflow");
}

#[given("the application window is narrow enough that View is outside the visible tab row")]
#[given("the narrow application window places View in the tab overflow menu")]
fn overflow_view_in_overflow(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "overflow_view_in_overflow");
}

#[given("a part is active in the MCAD Software with Tools active in tabs-only ribbon display")]
fn overflow_part_with_minimized_tools(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "overflow_part_with_minimized_tools",
    );
}

#[when("the user clicks the ribbon tab overflow control")]
#[when("the user opens the ribbon tab overflow menu")]
#[when("the user reopens the ribbon tab overflow menu")]
#[when("the user clicks the overflow control again")]
fn overflow_open_overflow(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "overflow_open_overflow");
}

#[then("a menu lists the tabs that do not fit in the row, including View")]
fn overflow_hidden_tabs_listed(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "overflow_hidden_tabs_listed");
}

#[when("the user selects View from the overflow menu")]
fn overflow_select_hidden_view(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "overflow_select_hidden_view");
}

#[when("the user opens the tab overflow menu and selects View")]
#[when("the user selects View from the tab overflow menu")]
fn overflow_open_and_select_view(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "overflow_open_and_select_view");
}

#[then("the overflow menu closes")]
fn overflow_overflow_menu_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "overflow_overflow_menu_closed");
}

#[then("the View command groups remain displayed")]
#[then("the overflow menu closes and the View command groups remain displayed")]
fn overflow_view_commands_remain(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "overflow_view_commands_remain");
}

#[when("the user clicks the visible Tools tab")]
#[when("the user selects the visible Tools tab")]
fn overflow_click_visible_tools(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "overflow_click_visible_tools");
}

#[then("Tools becomes active and its command groups replace the View groups")]
fn overflow_tools_replace_view(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "overflow_tools_replace_view");
}

#[then("no temporary ribbon command panel opens")]
fn overflow_no_temporary_ribbon(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "overflow_no_temporary_ribbon");
}

#[then("the menu closes and the View command groups replace the Manage command groups")]
fn overflow_view_commands_replace_manage(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "overflow_view_commands_replace_manage",
    );
}

#[then("View remains outside the visible tab row at this window width")]
fn overflow_view_stays_hidden(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "overflow_view_stays_hidden");
}

#[then("View is visible and active in the tab row")]
#[then("View is visible as the active tab")]
fn overflow_view_visible_and_active(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "overflow_view_visible_and_active");
}

#[then("its command groups and the part remain visible")]
fn overflow_view_groups_and_part(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "overflow_view_groups_and_part");
}

#[given("a part document is open in the MCAD Software at a wide desktop width")]
fn quiet_tiles_contract_part_open_wide(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "quiet_tiles_contract_part_open_wide",
    );
}

#[then(
    "resting ribbon command tiles use transparent backgrounds with 6px left inset, 6px icon-to-text gap, pixel-snapped icons, and zero opaque icon backplates"
)]
fn quiet_tiles_contract_resting_ribbon_tiles_quiet(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "quiet_tiles_contract_resting_ribbon_tiles_quiet",
    );
}
