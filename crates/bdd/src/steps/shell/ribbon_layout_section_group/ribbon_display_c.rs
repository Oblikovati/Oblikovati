// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part C (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("a temporary Modify panel displays modification commands")]
fn drawing_modify_panel(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "drawing_modify_panel");
}

#[when("I click an empty area of the drawing outside the panel")]
#[when("the user clicks an empty area of the drawing outside the panel")]
fn drawing_click_drawing(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "drawing_click_drawing");
}

#[then("the temporary Modify panel closes")]
fn drawing_modify_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "drawing_modify_closed");
}

#[then("the compact group buttons remain visible")]
fn drawing_compact_remains(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "drawing_compact_remains");
}

#[given("a drawing is active in the MCAD Software")]
fn drawing_a_drawing_active(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "drawing_a_drawing_active");
}

#[given("the temporary Create group panel is open")]
fn drawing_create_group_open(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "drawing_create_group_open");
}

#[given("the Home workspace is available as a document tab")]
fn home_transition_home_tab_available(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "home_transition_home_tab_available",
    );
}

#[then("the Home workspace is displayed")]
fn home_transition_home_workspace_visible(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "home_transition_home_workspace_visible",
    );
}

#[then("the full Tools ribbon remains displayed with Home-context commands")]
#[then("the full Tools ribbon is displayed with part-context commands")]
fn home_transition_tools_commands_visible(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "home_transition_tools_commands_visible",
    );
}

#[then("Document Settings is unavailable")]
fn home_transition_document_settings_disabled(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "home_transition_document_settings_disabled",
    );
}

#[then("Document Settings is available")]
fn home_transition_document_settings_enabled(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "home_transition_document_settings_enabled",
    );
}

#[when("the user selects the open part document tab")]
#[when("the user selects the open part document tab again")]
fn home_transition_activate_open_part(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "home_transition_activate_open_part",
    );
}

#[then("the part workspace and its model browser are displayed")]
#[then("the part workspace and model browser appear")]
fn home_transition_part_workspace_visible(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "home_transition_part_workspace_visible",
    );
}

#[given("the ribbon display policy is \"Minimize to Tabs\"")]
#[given("the ribbon display control is set to toggle between the full ribbon and tabs only")]
fn home_transition_tabs_policy_selected(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "home_transition_tabs_policy_selected",
    );
}

#[given("the ribbon is minimized to tabs")]
fn home_transition_minimize_to_tabs(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "home_transition_minimize_to_tabs");
}

#[given("the Tools ribbon tab is visible")]
#[then("the Tools ribbon tab is visible")]
fn home_transition_tools_tab_visible(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "home_transition_tools_tab_visible");
}

#[then("the Tools ribbon tab remains selected")]
#[then("the Tools ribbon tab is selected")]
fn home_transition_tools_tab_selected(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "home_transition_tools_tab_selected",
    );
}

#[given("the Home workspace is active")]
fn home_transition_activate_home(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "home_transition_activate_home");
}

#[then("the Home-context Tools commands appear temporarily")]
#[then("the part-context Tools commands appear temporarily")]
fn home_transition_temporary_tools_commands(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "home_transition_temporary_tools_commands",
    );
}

#[then("the temporary Home-context commands are closed")]
#[then("the temporary part-context commands are closed")]
fn home_transition_temporary_commands_closed(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "home_transition_temporary_commands_closed",
    );
}

#[then("the part ribbon remains minimized to tabs")]
#[then("the Home ribbon remains minimized to tabs")]
fn home_transition_tabs_only_remains(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "home_transition_tabs_only_remains");
}

#[given("`fixtures/cad/docking-visible-solid-current.opd` is open in a wide restored window")]
fn layout_contract_wide_restored(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "layout_contract_wide_restored");
}

#[when("the user switches across the 3D Model, Sketch, Tools, Manage, View, and Annotate tabs")]
fn layout_contract_inspect_tabs(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "layout_contract_inspect_tabs");
}

#[then(
    "the ribbon tab strip and command area retain the same height on every tab without vertical shift or a horizontal scrollbar"
)]
fn layout_contract_consistent_height(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "layout_contract_consistent_height");
}

#[then(
    "ribbon groups remain expanded whenever their combined width fits within the available ribbon width"
)]
fn layout_contract_expanded_when_fit(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "layout_contract_expanded_when_fit");
}

#[when("the user narrows the window until groups must compact")]
fn layout_contract_narrow(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "layout_contract_narrow");
}

#[then(
    "compacted groups render as icon-and-label buttons with a dropdown indicator rather than blank placeholder boxes"
)]
fn layout_contract_compact_button_artwork(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "layout_contract_compact_button_artwork",
    );
}

#[given("a part is active in the MCAD Software with the full Manage ribbon displayed")]
fn manage_insert_part_on_manage(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "manage_insert_part_on_manage");
}

#[given("the Insert panel displays its commands directly at the wider window size")]
#[then("the Insert commands appear directly in the ribbon again")]
fn manage_insert_insert_commands_inline(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "manage_insert_insert_commands_inline",
    );
}

#[when("the user narrows the application window until Insert becomes a compact panel button")]
fn manage_insert_narrow_insert(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "manage_insert_narrow_insert");
}

#[then("the Manage tab remains active")]
fn manage_insert_manage_stays_active(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "manage_insert_manage_stays_active");
}

#[when("the user clicks the compact Insert panel button")]
fn manage_insert_open_insert(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "manage_insert_open_insert");
}

#[then("a temporary Insert panel opens below the ribbon with its commands")]
fn manage_insert_insert_commands_open(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "manage_insert_insert_commands_open",
    );
}

#[then("the temporary panel closes and the compact Insert button remains visible")]
fn manage_insert_insert_commands_closed(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "manage_insert_insert_commands_closed",
    );
}

#[when("the user selects Measure")]
fn measure_select_measure(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "measure_select_measure");
}
