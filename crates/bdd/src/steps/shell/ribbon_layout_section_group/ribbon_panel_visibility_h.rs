// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-panel-visibility` part H (#4307).

use crate::{
    steps::shell::helpers::{set_kv, step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the ribbon context menu closes")]
fn context_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "context_closed");
}

#[then("Create and Modify remain visible")]
fn create_modify_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "create_modify_visible");
}

#[then("Parameters remains hidden")]
fn parameters_stays_hidden(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "parameters_stays_hidden");
}

#[then("the other compact group buttons remain visible")]
fn other_compact_groups(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "other_compact_groups");
}

#[then("Navigate is unchecked in Show Panels")]
fn navigate_unchecked_in_menu(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "navigate_unchecked_in_menu",
    );
}

#[given("the Team Web panel is visible")]
fn tools_panels_initial_team_web(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "tools_panels_initial_team_web",
    );
}

#[given("the Find panel is visible")]
#[given("the Find and Tutorials panels are both visible")]
fn tools_panels_initial_find(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "tools_panels_initial_find",
    );
}

#[given("the Tutorials panel is visible after Team Web")]
#[given("the Tutorials panel is visible")]
fn tools_panels_enable_tutorials(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "tools_panels_enable_tutorials",
    );
}

#[when("the user opens Show Panels from the Options panel title menu")]
#[when("the user opens Show Panels from the Options panel title context menu")]
#[when("the user opens Show Panels from a ribbon panel title context menu")]
#[when("the user reopens Show Panels from the Options panel title menu")]
#[when("the user opens Show Panels again")]
fn tools_panels_options_show_panels(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "tools_panels_options_show_panels",
    );
}

#[when("the user opens Show Panels from the Tools tab context menu")]
#[when("the user reopens Show Panels")]
#[when("the user opens Show Panels on the Tools tab")]
fn tools_panels_tools_tab_show_panels(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "tools_panels_tools_tab_show_panels",
    );
}

#[then(regex = r"^(Team Web|Tutorials) is (checked|unchecked)$")]
fn tools_panels_panel_check(world: &mut BddWorld, name: String, expected: String) {
    set_kv(world, "ribbon_panel_visibility.name", name);
    set_kv(world, "ribbon_panel_visibility.expected", expected);
    step_check(world, "ribbon_panel_visibility", "tools_panels_panel_check");
}

#[when(regex = r"^the user selects (Team Web|Tutorials|Find)(?: again)?$")]
fn tools_panels_choose_panel(world: &mut BddWorld, panel: String) {
    set_kv(world, "ribbon_panel_visibility.panel", panel);
    step_op(
        world,
        "ribbon_panel_visibility",
        "tools_panels_choose_panel",
    );
}

#[then(regex = r"^the (Team Web|Tutorials|Find) panel disappears from the (?:Tools )?ribbon$")]
fn tools_panels_panel_hidden(world: &mut BddWorld, panel: String) {
    set_kv(world, "ribbon_panel_visibility.panel", panel);
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_panels_panel_hidden",
    );
}

#[then("Tutorials is checked in the panel list")]
fn tools_panels_tutorials_checked_in_list(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_panels_tutorials_checked_in_list",
    );
}

#[then("Tutorials is unchecked in the panel list")]
fn tools_panels_tutorials_unchecked_in_list(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_panels_tutorials_unchecked_in_list",
    );
}

#[then("the other visible Tools panels remain available")]
fn tools_panels_other_tools_remain(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_panels_other_tools_remain",
    );
}

#[then("the Team Web panel appears on the Tools ribbon")]
fn tools_panels_team_web_returns(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_panels_team_web_returns",
    );
}

#[then("the Tutorials panel reappears after Team Web")]
fn tools_panels_tutorials_after_team_web(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_panels_tutorials_after_team_web",
    );
}

#[then(regex = r"^Show Panels marks (Team Web|Tutorials) as visible$")]
fn tools_panels_restored_panel_is_checked(world: &mut BddWorld, panel: String) {
    set_kv(world, "ribbon_panel_visibility.panel", panel);
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_panels_restored_panel_is_checked",
    );
}

#[when("the user hides Find from Show Panels on the Tools tab")]
fn tools_panels_hide_find(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "tools_panels_hide_find");
}

#[when("the user switches to 3D Model and returns to Tools")]
fn tools_panels_round_trip_to_model(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "tools_panels_round_trip_to_model",
    );
}

#[then("the Find panel remains hidden")]
fn tools_panels_find_still_hidden(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_panels_find_still_hidden",
    );
}

#[then("Find is unchecked and Tutorials remains checked")]
fn tools_panels_independent_tools_choices(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_panels_independent_tools_choices",
    );
}

#[then("the Find panel reappears before Team Web")]
fn tools_panels_find_before_team_web(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_panels_find_before_team_web",
    );
}

#[then("Find and Tutorials are both visible")]
fn tools_panels_find_and_tutorials_visible(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_panels_find_and_tutorials_visible",
    );
}

#[then("Tutorials remains visible")]
fn tools_panels_tutorials_remains_visible(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_panels_tutorials_remains_visible",
    );
}

#[then("Find is unchecked while Tutorials remains checked")]
fn tools_panels_confirm_find_is_hidden(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_panels_confirm_find_is_hidden",
    );
}

#[then("Find and Tutorials are both checked")]
fn tools_panels_confirm_both_panels_are_checked(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_panels_confirm_both_panels_are_checked",
    );
}

#[given("the full Tools ribbon is active")]
fn tools_panels_full_tools_with_tutorials(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "tools_panels_full_tools_with_tutorials",
    );
}

#[when("the user right-clicks the inactive 3D Model tab")]
fn tools_panels_right_click_model_tab(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "tools_panels_right_click_model_tab",
    );
}

#[then("the Tools ribbon remains active")]
#[then("the 3D Model tab remains inactive")]
fn tools_panels_tools_remains_active(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_panels_tools_remains_active",
    );
}

#[then("the ribbon context menu is visible")]
fn tools_panels_context_menu_visible(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_panels_context_menu_visible",
    );
}

#[when("the user opens Show Panels from that menu")]
fn tools_panels_open_current_panel_menu(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "tools_panels_open_current_panel_menu",
    );
}

#[then(
    "the submenu lists Measure, Material and Appearance, Options, Clipboard, Find, Team Web and Tutorials"
)]
fn tools_panels_active_tools_entries(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_panels_active_tools_entries",
    );
}

#[then("each listed Tools panel is checked")]
fn tools_panels_active_tools_checked(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_panels_active_tools_checked",
    );
}
