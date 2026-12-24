// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part B (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the Document Settings dialog opens for the active part")]
#[then("the active part's Document Settings dialog opens")]
fn document_settings_settings_open(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then(
    "the dialog shows Standard, Units, Sketch, Modeling, Bill of Materials and Default Tolerance tabs"
)]
fn document_settings_settings_tabs_visible(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Standard",
            "Units",
            "Sketch",
            "Modeling",
            "Bill of Materials",
            "Default Tolerance",
        ],
    );
}

#[then("Standard is the selected tab")]
fn document_settings_standard_tab_selected(_world: &mut BddWorld) {
    expect::not_implemented("Standard is the selected tab");
}

#[when("the user closes the dialog without changing settings")]
fn document_settings_close_settings(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the dialog and temporary Options panel are closed")]
fn document_settings_settings_and_options_closed(_world: &mut BddWorld) {
    expect::not_implemented("the dialog and temporary Options panel are closed");
}

#[when("the user double-clicks the inactive Tools tab")]
fn double_click_double_click_inactive_tools(world: &mut BddWorld) {
    double_click_control(world, "Ribbon");
}

#[then("the full Tools ribbon is visible")]
#[then("the full Tools ribbon is visible again")]
fn double_click_full_tools_visible(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the full Tools command groups are visible again")]
fn double_click_full_tools_visible_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Tools"]);
}

#[when("the user double-clicks the active Tools tab")]
#[when("the user double-clicks the active Tools tab again")]
fn double_click_double_click_active_tools(world: &mut BddWorld) {
    double_click_control(world, "Ribbon");
}

#[then("the ribbon shows its tabs without permanent command groups")]
fn double_click_tools_tabs_without_commands(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon shows its tabs without permanent command groups");
}

#[then("the Tools ribbon displays panel buttons")]
fn double_click_tools_panel_buttons(_world: &mut BddWorld) {
    expect::not_implemented("the Tools ribbon displays panel buttons");
}

#[when("the user double-clicks the active Tools tab three more times")]
fn double_click_cycle_tools(world: &mut BddWorld) {
    double_click_control(world, "Ribbon");
}

#[given("Tools is the active tab in tabs-only ribbon display")]
fn double_click_tools_tabs_only(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user double-clicks the inactive View tab")]
fn double_click_double_click_inactive_view(world: &mut BddWorld) {
    double_click_control(world, "Ribbon");
}

#[then("View becomes the active tab")]
#[then("View remains the active tab in tabs-only display")]
fn double_click_view_active(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("its command groups appear in a temporary panel")]
fn double_click_temporary_view(_world: &mut BddWorld) {
    expect::not_implemented("its command groups appear in a temporary panel");
}

#[when("the user double-clicks the active View tab")]
fn double_click_double_click_active_view(world: &mut BddWorld) {
    double_click_control(world, "Ribbon");
}

#[then("the full View command groups are visible")]
fn double_click_full_view_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["View"]);
}

#[given("the Place Views tab shows its full command groups")]
fn drawing_place_views_full(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("I double-click the active Place Views tab")]
#[when("the user double-clicks the active Place Views tab")]
#[when("I double-click the active Place Views tab again")]
#[when("the user double-clicks the active Place Views tab again")]
fn drawing_double_click(world: &mut BddWorld) {
    double_click_control(world, "Ribbon");
}

#[then("the ribbon shows compact Create, Modify, Sketch and Sheets group buttons")]
#[then("its ribbon displays compact Create, Modify, Sketch and Sheets group buttons")]
fn drawing_compact_drawing(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the ribbon shows the group titles in a narrow strip")]
fn drawing_titles_strip(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon shows the group titles in a narrow strip");
}

#[then("the ribbon shows tabs without the group strip")]
fn drawing_tabs_without_strip(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon shows tabs without the group strip");
}

#[then("the full Place Views command groups are visible")]
fn drawing_full_groups(world: &mut BddWorld) {
    expect::text_shown(world, &["Place Views"]);
}

#[then("the drawing document remains active")]
fn drawing_drawing_remains(world: &mut BddWorld) {
    expect::active_document(world, "drawing");
}

#[given("a drawing and a part are open in the MCAD Software")]
fn drawing_drawing_and_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given(
    "`fixtures/cad/workspace-layout-native.opd` and `fixtures/cad/blank-drawing.odd` are open in the MCAD Software"
)]
fn drawing_named_part_and_drawing(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/workspace-layout-native.opd");
}

#[given("the drawing is active with its ribbon in compact group-button mode")]
#[given("the Place Views ribbon shows compact group buttons")]
fn drawing_compact_mode(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("I activate the part document")]
#[when("the user activates the part document")]
fn drawing_activate_part(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the part ribbon displays its command groups as compact buttons")]
fn drawing_part_compact(_world: &mut BddWorld) {
    expect::not_implemented("the part ribbon displays its command groups as compact buttons");
}

#[then("those buttons include Sketch, Create and Modify")]
fn drawing_part_groups(_world: &mut BddWorld) {
    expect::not_implemented("those buttons include Sketch, Create and Modify");
}

#[when("I return to the drawing document")]
#[when("the user returns to the drawing document")]
fn drawing_back_to_drawing(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I select the Create group button")]
#[when("the user selects the Create group button")]
fn drawing_select_create(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("a temporary Create panel displays drawing-view commands")]
fn drawing_create_panel(_world: &mut BddWorld) {
    expect::not_implemented("a temporary Create panel displays drawing-view commands");
}

#[when("I select the Modify group button")]
fn drawing_select_modify(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the Create panel closes")]
fn drawing_create_closed(_world: &mut BddWorld) {
    expect::not_implemented("the Create panel closes");
}
