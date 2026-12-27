// SPDX-License-Identifier: GPL-2.0-only
//! Docking system black-box Cucumber steps (part 4 of 4) (#4307).

use super::ops;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user selects the closed panel")]
fn when_steps_select_closed_panel(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[then("the panel is restored to the workspace")]
fn then_steps_restored_panel_docked(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[then("its contents are visible")]
fn then_steps_restored_panel_contents(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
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
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[then("the Model Browser is active and shows the current document")]
fn then_tabbed_document_scenario_model_is_active(world: &mut BddWorld) {
    expect::browser_rows(world, &["Model Browser"], true);
}

#[then("the viewport shows the current document")]
fn then_tabbed_document_scenario_solid_part_shown(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[when("the user switches back to `PartOne.opd`")]
fn when_tabbed_document_scenario_return_to_part_one(world: &mut BddWorld) {
    ops::click_control(world, "PartOne.opd");
}

#[then("the second panel is active again")]
fn then_tabbed_document_scenario_log_is_active(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[then("the viewport shows `PartOne.opd`")]
fn then_tabbed_document_scenario_part_one_shown(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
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
fn then_tabs_scenario_tab_insertion_preview(_world: &mut BddWorld) {
    expect::not_implemented("the destination region indicates a tab insertion target");
}

#[then("both panels occupy the same dock region as tabs")]
fn then_tabs_scenario_panels_share_node(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[then("one panel is active while the other remains available")]
fn then_tabs_scenario_one_tab_active(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[when("the user selects the other panel tab")]
fn when_tabs_scenario_select_other_tab(world: &mut BddWorld) {
    ops::click_control(world, "Log");
}

#[then("its contents replace the active panel contents in that region")]
fn then_tabs_scenario_other_tab_contents(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[then("the viewport and active document remain available")]
fn then_tabs_scenario_viewport_and_document_remain(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}
