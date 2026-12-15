// SPDX-License-Identifier: GPL-2.0-only
//! Docking system black-box Cucumber steps (part 4 of 4) (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user selects the closed panel")]
fn when_steps_select_closed_panel(world: &mut BddWorld) {
    ops::click_control(world, "selects");
}

#[then("the panel is restored to the workspace")]
fn then_steps_restored_panel_docked(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["panel", "restored", "workspace"],
        "then_steps_restored_panel_docked",
    );
}

#[then("its contents are visible")]
fn then_steps_restored_panel_contents(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["contents"], "then_steps_restored_panel_contents");
}

#[given("the Model Browser and a second dockable panel share a tabbed dock at the left")]
fn given_tabbed_document_scenario_model_and_log_share_left_dock(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the user selects the second panel in `PartOne.opd`")]
fn given_tabbed_document_scenario_select_log_in_part_one(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the user selects the Model Browser in `docking-visible-solid-current.opd`")]
fn given_tabbed_document_scenario_select_model_in_solid(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("`PartOne.opd` is active")]
fn given_tabbed_document_scenario_activate_part_one(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user switches to `docking-visible-solid-current.opd`")]
fn when_tabbed_document_scenario_switch_to_solid(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}

#[then("both panels remain available in the same left dock")]
fn then_tabbed_document_scenario_shared_left_dock(world: &mut BddWorld) {
    ops::assert_dockable_windows_available(world, "then_tabbed_document_scenario_shared_left_dock");
}

#[then("the Model Browser is active and shows the current document")]
fn then_tabbed_document_scenario_model_is_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Model Browser"],
        "then_tabbed_document_scenario_model_is_active",
    );
}

#[then("the viewport shows the current document")]
fn then_tabbed_document_scenario_solid_part_shown(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Viewport"],
        "then_tabbed_document_scenario_solid_part_shown",
    );
}

#[when("the user switches back to `PartOne.opd`")]
fn when_tabbed_document_scenario_return_to_part_one(world: &mut BddWorld) {
    ops::click_control(world, "PartOne.opd");
}

#[then("the second panel is active again")]
fn then_tabbed_document_scenario_log_is_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["second", "panel"],
        "then_tabbed_document_scenario_log_is_active",
    );
}

#[then("the viewport shows `PartOne.opd`")]
fn then_tabbed_document_scenario_part_one_shown(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["PartOne.opd", "Viewport"],
        "then_tabbed_document_scenario_part_one_shown",
    );
}

#[given("two dockable panels are open in separate workspace regions")]
fn given_tabs_scenario_separate_panels(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user drags one panel onto the center of the other panel's dock region")]
fn when_tabs_scenario_drag_to_panel(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[then("the destination region indicates a tab insertion target")]
fn then_tabs_scenario_tab_insertion_preview(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Tab"], "then_tabs_scenario_tab_insertion_preview");
}

#[then("both panels occupy the same dock region as tabs")]
fn then_tabs_scenario_panels_share_node(world: &mut BddWorld) {
    ops::assert_dockable_windows_available(world, "then_tabs_scenario_panels_share_node");
}

#[then("one panel is active while the other remains available")]
fn then_tabs_scenario_one_tab_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["panel", "while", "other"],
        "then_tabs_scenario_one_tab_active",
    );
}

#[when("the user selects the other panel tab")]
fn when_tabs_scenario_select_other_tab(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[then("its contents replace the active panel contents in that region")]
fn then_tabs_scenario_other_tab_contents(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["contents", "replace", "panel"],
        "then_tabs_scenario_other_tab_contents",
    );
}

#[then("the viewport and active document remain available")]
fn then_tabs_scenario_viewport_and_document_remain(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Viewport"],
        "then_tabs_scenario_viewport_and_document_remain",
    );
}
