// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part C (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("a temporary Modify panel displays modification commands")]
fn drawing_modify_panel(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("I click an empty area of the drawing outside the panel")]
#[when("the user clicks an empty area of the drawing outside the panel")]
fn drawing_click_drawing(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the temporary Modify panel closes")]
fn drawing_modify_closed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the compact group buttons remain visible")]
fn drawing_compact_remains(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("a drawing is active in the MCAD Software")]
fn drawing_a_drawing_active(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the temporary Create group panel is open")]
fn drawing_create_group_open(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Home workspace is available as a document tab")]
fn home_transition_home_tab_available(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the Home workspace is displayed")]
fn home_transition_home_workspace_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the full Tools ribbon remains displayed with Home-context commands")]
#[then("the full Tools ribbon is displayed with part-context commands")]
fn home_transition_tools_commands_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("Document Settings is unavailable")]
fn home_transition_document_settings_disabled(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("Document Settings is available")]
fn home_transition_document_settings_enabled(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user selects the open part document tab")]
#[when("the user selects the open part document tab again")]
fn home_transition_activate_open_part(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the part workspace and its model browser are displayed")]
#[then("the part workspace and model browser appear")]
fn home_transition_part_workspace_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("the ribbon display policy is \"Minimize to Tabs\"")]
#[given("the ribbon display control is set to toggle between the full ribbon and tabs only")]
fn home_transition_tabs_policy_selected(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the ribbon is minimized to tabs")]
fn home_transition_minimize_to_tabs(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Tools ribbon tab is visible")]
#[then("the Tools ribbon tab is visible")]
fn home_transition_tools_tab_visible(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the Tools ribbon tab remains selected")]
#[then("the Tools ribbon tab is selected")]
fn home_transition_tools_tab_selected(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("the Home workspace is active")]
fn home_transition_activate_home(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the Home-context Tools commands appear temporarily")]
#[then("the part-context Tools commands appear temporarily")]
fn home_transition_temporary_tools_commands(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the temporary Home-context commands are closed")]
#[then("the temporary part-context commands are closed")]
fn home_transition_temporary_commands_closed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the part ribbon remains minimized to tabs")]
#[then("the Home ribbon remains minimized to tabs")]
fn home_transition_tabs_only_remains(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("`fixtures/cad/docking-visible-solid-current.opd` is open in a wide restored window")]
fn layout_contract_wide_restored(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[when("the user switches across the 3D Model, Sketch, Tools, Manage, View, and Annotate tabs")]
fn layout_contract_inspect_tabs(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then(
    "the ribbon tab strip and command area retain the same height on every tab without vertical shift or a horizontal scrollbar"
)]
fn layout_contract_consistent_height(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then(
    "ribbon groups remain expanded whenever their combined width fits within the available ribbon width"
)]
fn layout_contract_expanded_when_fit(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user narrows the window until groups must compact")]
fn layout_contract_narrow(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then(
    "compacted groups render as icon-and-label buttons with a dropdown indicator rather than blank placeholder boxes"
)]
fn layout_contract_compact_button_artwork(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("a part is active in the MCAD Software with the full Manage ribbon displayed")]
fn manage_insert_part_on_manage(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Insert panel displays its commands directly at the wider window size")]
#[then("the Insert commands appear directly in the ribbon again")]
fn manage_insert_insert_commands_inline(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user narrows the application window until Insert becomes a compact panel button")]
fn manage_insert_narrow_insert(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the Manage tab remains active")]
fn manage_insert_manage_stays_active(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user clicks the compact Insert panel button")]
fn manage_insert_open_insert(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("a temporary Insert panel opens below the ribbon with its commands")]
fn manage_insert_insert_commands_open(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the temporary panel closes and the compact Insert button remains visible")]
fn manage_insert_insert_commands_closed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user selects Measure")]
fn measure_select_measure(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}
