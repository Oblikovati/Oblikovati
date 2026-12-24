// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-panel-visibility` part B (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user opens the panel selector and selects Modify")]
fn hidden_expansion_open_selector_and_restore_modify(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the Modify main panel returns")]
fn hidden_expansion_modify_returns(_world: &mut BddWorld) {
    expect::not_implemented("the Modify main panel returns");
}

#[when("the user clicks the panel selector control")]
fn hidden_expansion_dismiss_selector_with_its_button(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the selector closes and the Modify main panel remains visible")]
fn hidden_expansion_modify_remains_after_selector(_world: &mut BddWorld) {
    expect::not_implemented("the selector closes and the Modify main panel remains visible");
}

#[given("the top-docked ribbon is minimized to tabs with 3D Model active")]
fn minimized_context_minimized_model(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Modify panel is visible and Parameters is hidden")]
fn minimized_context_configured_panels(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user right-clicks the 3D Model tab")]
fn minimized_context_right_click_model(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("the ribbon context menu is displayed")]
#[then("the ribbon context menu opens")]
fn minimized_context_context_open(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user opens Show Panels")]
fn minimized_context_open_show_panels(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the submenu lists the 3D Model panels")]
fn minimized_context_model_panels(_world: &mut BddWorld) {
    expect::not_implemented("the submenu lists the 3D Model panels");
}

#[then("Modify is checked and Parameters is unchecked")]
fn minimized_context_panel_checks(world: &mut BddWorld) {
    expect::widget_checked(world, &["Modify"], true);
    expect::widget_checked(world, &["Parameters"], false);
}

#[then("the ribbon remains minimized to tabs")]
fn minimized_context_still_minimized(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon remains minimized to tabs");
}

#[then("both menus close")]
fn minimized_context_menus_closed(_world: &mut BddWorld) {
    expect::not_implemented("both menus close");
}

#[when("the user selects the unchecked Parameters entry")]
fn minimized_context_enable_parameters(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the menus close and the ribbon remains minimized to tabs")]
fn minimized_context_menus_close_without_expanding(_world: &mut BddWorld) {
    expect::not_implemented("the menus close and the ribbon remains minimized to tabs");
}

#[when("the user clicks the 3D Model tab once")]
fn minimized_context_open_temporary_tab(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the temporary command area opens")]
fn minimized_context_temporary_tab_open(_world: &mut BddWorld) {
    expect::not_implemented("the temporary command area opens");
}

#[then("it contains the Parameters panel")]
fn minimized_context_temporary_parameters(world: &mut BddWorld) {
    expect::text_shown(world, &["Parameters"]);
}

#[when("the user double-clicks the 3D Model tab")]
fn minimized_context_restore_full_ribbon(world: &mut BddWorld) {
    double_click_control(world, "Ribbon");
}

#[then("the full ribbon is restored")]
fn minimized_context_full_ribbon(_world: &mut BddWorld) {
    expect::not_implemented("the full ribbon is restored");
}

#[then("the Parameters panel is visible")]
fn minimized_context_parameters_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Parameters"]);
}

#[given("the Simulation panel is enabled for 3D Model")]
fn minimized_context_simulation_enabled(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("Simulation is checked in the panel list")]
fn minimized_context_simulation_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Simulation"], true);
}

#[then("Simulation is unchecked")]
fn minimized_context_simulation_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Simulation"], false);
}

#[when("the user selects Simulation")]
fn minimized_context_select_simulation(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the temporary ribbon opens without a Simulation panel")]
fn minimized_context_temporary_ribbon_omits_simulation(_world: &mut BddWorld) {
    expect::not_implemented("the temporary ribbon opens without a Simulation panel");
}

#[then("the menus and temporary ribbon close")]
fn minimized_context_menus_and_temporary_ribbon_close(_world: &mut BddWorld) {
    expect::not_implemented("the menus and temporary ribbon close");
}

#[then("the full ribbon is visible with the Simulation panel")]
fn minimized_context_full_ribbon_shows_simulation(_world: &mut BddWorld) {
    expect::not_implemented("the full ribbon is visible with the Simulation panel");
}

#[when("the user opens Show Panels from the active tab context menu")]
#[when("the user reopens Show Panels from the active tab context menu")]
fn modify_expansion_model_tab_show_panels(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("Modify is checked in the panel list")]
fn modify_expansion_modify_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Modify"], true);
}

#[then("the Modify panel and its additional command area are hidden")]
fn modify_expansion_modify_and_expansion_hidden(_world: &mut BddWorld) {
    expect::not_implemented("the Modify panel and its additional command area are hidden");
}

#[then("the main Modify panel is visible")]
fn modify_expansion_main_modify_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Modify"]);
}

#[then("the additional command area remains closed")]
fn modify_expansion_expansion_closed(_world: &mut BddWorld) {
    expect::not_implemented("the additional command area remains closed");
}

#[given("the full Manage ribbon is active")]
fn panel_inventory_activate_manage(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the Manage ribbon remains active")]
fn panel_inventory_manage_active(_world: &mut BddWorld) {
    expect::not_implemented("the Manage ribbon remains active");
}

#[when("the user opens Show Panels from the Manage ribbon context menu")]
fn panel_inventory_manage_panel_menu(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}
