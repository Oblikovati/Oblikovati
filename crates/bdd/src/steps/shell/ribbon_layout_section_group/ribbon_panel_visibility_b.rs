// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-panel-visibility` part B (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user opens the panel selector and selects Modify")]
fn hidden_expansion_open_selector_and_restore_modify(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "hidden_expansion_open_selector_and_restore_modify",
    );
}

#[then("the Modify main panel returns")]
fn hidden_expansion_modify_returns(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "hidden_expansion_modify_returns",
    );
}

#[when("the user clicks the panel selector control")]
fn hidden_expansion_dismiss_selector_with_its_button(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "hidden_expansion_dismiss_selector_with_its_button",
    );
}

#[then("the selector closes and the Modify main panel remains visible")]
fn hidden_expansion_modify_remains_after_selector(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "hidden_expansion_modify_remains_after_selector",
    );
}

#[given("the top-docked ribbon is minimized to tabs with 3D Model active")]
fn minimized_context_minimized_model(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "minimized_context_minimized_model",
    );
}

#[given("the Modify panel is visible and Parameters is hidden")]
fn minimized_context_configured_panels(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "minimized_context_configured_panels",
    );
}

#[when("the user right-clicks the 3D Model tab")]
fn minimized_context_right_click_model(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "minimized_context_right_click_model",
    );
}

#[then("the ribbon context menu is displayed")]
#[then("the ribbon context menu opens")]
fn minimized_context_context_open(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "minimized_context_context_open",
    );
}

#[when("the user opens Show Panels")]
fn minimized_context_open_show_panels(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "minimized_context_open_show_panels",
    );
}

#[then("the submenu lists the 3D Model panels")]
fn minimized_context_model_panels(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "minimized_context_model_panels",
    );
}

#[then("Modify is checked and Parameters is unchecked")]
fn minimized_context_panel_checks(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "minimized_context_panel_checks",
    );
}

#[then("the ribbon remains minimized to tabs")]
fn minimized_context_still_minimized(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "minimized_context_still_minimized",
    );
}

#[when("the user presses Escape twice")]
fn minimized_context_escape_twice(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "minimized_context_escape_twice",
    );
}

#[then("both menus close")]
fn minimized_context_menus_closed(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "minimized_context_menus_closed",
    );
}

#[when("the user selects the unchecked Parameters entry")]
fn minimized_context_enable_parameters(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "minimized_context_enable_parameters",
    );
}

#[then("the menus close and the ribbon remains minimized to tabs")]
fn minimized_context_menus_close_without_expanding(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "minimized_context_menus_close_without_expanding",
    );
}

#[when("the user clicks the 3D Model tab once")]
fn minimized_context_open_temporary_tab(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "minimized_context_open_temporary_tab",
    );
}

#[then("the temporary command area opens")]
fn minimized_context_temporary_tab_open(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "minimized_context_temporary_tab_open",
    );
}

#[then("it contains the Parameters panel")]
fn minimized_context_temporary_parameters(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "minimized_context_temporary_parameters",
    );
}

#[when("the user double-clicks the 3D Model tab")]
fn minimized_context_restore_full_ribbon(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "minimized_context_restore_full_ribbon",
    );
}

#[then("the full ribbon is restored")]
fn minimized_context_full_ribbon(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "minimized_context_full_ribbon",
    );
}

#[then("the Parameters panel is visible")]
fn minimized_context_parameters_visible(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "minimized_context_parameters_visible",
    );
}

#[given("the Simulation panel is enabled for 3D Model")]
fn minimized_context_simulation_enabled(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "minimized_context_simulation_enabled",
    );
}

#[then("Simulation is checked in the panel list")]
fn minimized_context_simulation_checked(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "minimized_context_simulation_checked",
    );
}

#[then("Simulation is unchecked")]
fn minimized_context_simulation_unchecked(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "minimized_context_simulation_unchecked",
    );
}

#[when("the user selects Simulation")]
fn minimized_context_select_simulation(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "minimized_context_select_simulation",
    );
}

#[then("the temporary ribbon opens without a Simulation panel")]
fn minimized_context_temporary_ribbon_omits_simulation(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "minimized_context_temporary_ribbon_omits_simulation",
    );
}

#[then("the menus and temporary ribbon close")]
fn minimized_context_menus_and_temporary_ribbon_close(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "minimized_context_menus_and_temporary_ribbon_close",
    );
}

#[then("the full ribbon is visible with the Simulation panel")]
fn minimized_context_full_ribbon_shows_simulation(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "minimized_context_full_ribbon_shows_simulation",
    );
}

#[when("the user opens Show Panels from the active tab context menu")]
#[when("the user reopens Show Panels from the active tab context menu")]
fn modify_expansion_model_tab_show_panels(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "modify_expansion_model_tab_show_panels",
    );
}

#[then("Modify is checked in the panel list")]
fn modify_expansion_modify_checked(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "modify_expansion_modify_checked",
    );
}

#[then("the Modify panel and its additional command area are hidden")]
fn modify_expansion_modify_and_expansion_hidden(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "modify_expansion_modify_and_expansion_hidden",
    );
}

#[then("the main Modify panel is visible")]
fn modify_expansion_main_modify_visible(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "modify_expansion_main_modify_visible",
    );
}

#[then("the additional command area remains closed")]
fn modify_expansion_expansion_closed(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "modify_expansion_expansion_closed",
    );
}

#[given("the full Manage ribbon is active")]
fn panel_inventory_activate_manage(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "panel_inventory_activate_manage",
    );
}

#[then("the Manage ribbon remains active")]
fn panel_inventory_manage_active(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_inventory_manage_active",
    );
}

#[when("the user opens Show Panels from the Manage ribbon context menu")]
fn panel_inventory_manage_panel_menu(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "panel_inventory_manage_panel_menu",
    );
}
