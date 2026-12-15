// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part B (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the Document Settings dialog opens for the active part")]
#[then("the active part's Document Settings dialog opens")]
fn document_settings_settings_open(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "document_settings_settings_open");
}

#[then(
    "the dialog shows Standard, Units, Sketch, Modeling, Bill of Materials and Default Tolerance tabs"
)]
fn document_settings_settings_tabs_visible(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "document_settings_settings_tabs_visible",
    );
}

#[then("Standard is the selected tab")]
fn document_settings_standard_tab_selected(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "document_settings_standard_tab_selected",
    );
}

#[when("the user closes the dialog without changing settings")]
fn document_settings_close_settings(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "document_settings_close_settings");
}

#[then("the dialog and temporary Options panel are closed")]
fn document_settings_settings_and_options_closed(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "document_settings_settings_and_options_closed",
    );
}

#[when("the user double-clicks the inactive Tools tab")]
fn double_click_double_click_inactive_tools(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "double_click_double_click_inactive_tools",
    );
}

#[then("the full Tools ribbon is visible")]
#[then("the full Tools ribbon is visible again")]
#[then("the full Tools command groups are visible again")]
fn double_click_full_tools_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "double_click_full_tools_visible");
}

#[when("the user double-clicks the active Tools tab")]
#[when("the user double-clicks the active Tools tab again")]
fn double_click_double_click_active_tools(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "double_click_double_click_active_tools",
    );
}

#[then("the ribbon shows its tabs without permanent command groups")]
fn double_click_tools_tabs_without_commands(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "double_click_tools_tabs_without_commands",
    );
}

#[then("the Tools ribbon displays panel buttons")]
fn double_click_tools_panel_buttons(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "double_click_tools_panel_buttons");
}

#[when("the user double-clicks the active Tools tab three more times")]
fn double_click_cycle_tools(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "double_click_cycle_tools");
}

#[given("Tools is the active tab in tabs-only ribbon display")]
fn double_click_tools_tabs_only(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "double_click_tools_tabs_only");
}

#[when("the user double-clicks the inactive View tab")]
fn double_click_double_click_inactive_view(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "double_click_double_click_inactive_view",
    );
}

#[then("View becomes the active tab")]
#[then("View remains the active tab in tabs-only display")]
fn double_click_view_active(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "double_click_view_active");
}

#[then("its command groups appear in a temporary panel")]
fn double_click_temporary_view(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "double_click_temporary_view");
}

#[when("the user double-clicks the active View tab")]
fn double_click_double_click_active_view(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "double_click_double_click_active_view",
    );
}

#[then("the full View command groups are visible")]
fn double_click_full_view_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "double_click_full_view_visible");
}

#[given("the Place Views tab shows its full command groups")]
fn drawing_place_views_full(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "drawing_place_views_full");
}

#[when("I double-click the active Place Views tab")]
#[when("the user double-clicks the active Place Views tab")]
#[when("I double-click the active Place Views tab again")]
#[when("the user double-clicks the active Place Views tab again")]
fn drawing_double_click(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "drawing_double_click");
}

#[then("the ribbon shows compact Create, Modify, Sketch and Sheets group buttons")]
#[then("its ribbon displays compact Create, Modify, Sketch and Sheets group buttons")]
fn drawing_compact_drawing(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "drawing_compact_drawing");
}

#[then("the ribbon shows the group titles in a narrow strip")]
fn drawing_titles_strip(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "drawing_titles_strip");
}

#[then("the ribbon shows tabs without the group strip")]
fn drawing_tabs_without_strip(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "drawing_tabs_without_strip");
}

#[then("the full Place Views command groups are visible")]
fn drawing_full_groups(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "drawing_full_groups");
}

#[then("the drawing document remains active")]
fn drawing_drawing_remains(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "drawing_drawing_remains");
}

#[given("a drawing and a part are open in the MCAD Software")]
fn drawing_drawing_and_part(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "drawing_drawing_and_part");
}

#[given(
    "`fixtures/cad/workspace-layout-native.opd` and `fixtures/cad/blank-drawing.odd` are open in the MCAD Software"
)]
fn drawing_named_part_and_drawing(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "drawing_named_part_and_drawing");
}

#[given("the drawing is active with its ribbon in compact group-button mode")]
#[given("the Place Views ribbon shows compact group buttons")]
fn drawing_compact_mode(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "drawing_compact_mode");
}

#[when("I activate the part document")]
#[when("the user activates the part document")]
fn drawing_activate_part(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "drawing_activate_part");
}

#[then("the part ribbon displays its command groups as compact buttons")]
fn drawing_part_compact(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "drawing_part_compact");
}

#[then("those buttons include Sketch, Create and Modify")]
fn drawing_part_groups(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "drawing_part_groups");
}

#[when("I return to the drawing document")]
#[when("the user returns to the drawing document")]
fn drawing_back_to_drawing(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "drawing_back_to_drawing");
}

#[when("I select the Create group button")]
#[when("the user selects the Create group button")]
fn drawing_select_create(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "drawing_select_create");
}

#[then("a temporary Create panel displays drawing-view commands")]
fn drawing_create_panel(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "drawing_create_panel");
}

#[when("I select the Modify group button")]
fn drawing_select_modify(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "drawing_select_modify");
}

#[then("the Create panel closes")]
fn drawing_create_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "drawing_create_closed");
}
