// SPDX-License-Identifier: GPL-2.0-only
//! Home and recent documents black-box Cucumber steps (part 10 of 10) (#4307).

use crate::steps::shell::helpers::{set_flag, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I select List View")]
fn when_steps_select_list(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_steps_select_list");
}

#[when("the user switches back to List View")]
fn when_steps_select_list_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_steps_select_list_2");
}

#[when("I switch back to List View")]
fn when_steps_select_list_3(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_steps_select_list_3");
}

#[then("recent documents appear as rows with metadata columns")]
fn then_steps_list_rows(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_list_rows");
}

#[given("recent parts and assemblies are available")]
fn given_steps_parts_and_assemblies(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_steps_parts_and_assemblies", true);
}

#[given("no other rows are checked and no recent-document filters are active")]
fn given_steps_no_filters(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_steps_no_filters", true);
}

#[given("no recent-document filters are active")]
fn given_steps_no_filters_2(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_steps_no_filters_2", true);
}

#[when("the user opens Filter and selects Assembly")]
fn when_steps_filter_assembly(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_steps_filter_assembly");
}

#[when("I open Filter and select Assembly")]
fn when_steps_filter_assembly_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_steps_filter_assembly_2");
}

#[then("the recent list displays assembly documents")]
fn then_steps_assemblies_shown(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_assemblies_shown");
}

#[then("the filter control indicates one active filter")]
fn then_steps_one_filter(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_one_filter");
}

#[when("the user chooses Clear filters")]
fn when_steps_clear_filters(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_steps_clear_filters");
}

#[when("I choose Clear filters")]
fn when_steps_clear_filters_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_steps_clear_filters_2");
}

#[then("the Assembly filter is unchecked")]
fn then_steps_assembly_unchecked(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_assembly_unchecked");
}

#[then("recent parts and assemblies are displayed again")]
fn then_steps_both_again(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_both_again");
}

#[then("the broader recent list includes parts and assemblies")]
fn then_steps_both_again_2(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_both_again_2");
}

#[then("the Get Started tab is selected alongside the Tools tab")]
fn then_workspace_chrome_get_started_selected(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_workspace_chrome_get_started_selected",
    );
}

#[then("the Home left rail displays New Part, New, and Open actions")]
fn then_workspace_chrome_home_rail(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_workspace_chrome_home_rail");
}

#[then("the Home left rail shows the same New Part, New, and Open actions as cold startup")]
fn then_workspace_chrome_home_rail_2(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_workspace_chrome_home_rail_2");
}

#[then(
    "document-only side docks such as Model, Material Browser, and Appearance Browser are hidden"
)]
fn then_workspace_chrome_home_spans_workspace(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_workspace_chrome_home_spans_workspace",
    );
}

#[then("document-only side docks are hidden and the Recent list spans the workspace")]
fn then_workspace_chrome_home_spans_workspace_2(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_workspace_chrome_home_spans_workspace_2",
    );
}

#[then("the Recent list occupies the remaining workspace width with readable columns")]
fn then_workspace_chrome_recent_uses_home_area(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_workspace_chrome_recent_uses_home_area",
    );
}

#[then(
    "the ribbon shows the Home-context Get Started and Tools tabs with its display controls intact"
)]
fn then_workspace_chrome_home_ribbon(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_workspace_chrome_home_ribbon");
}

#[then(
    "the application title bar displays the application title without an inactive document name"
)]
fn then_workspace_chrome_startup_title(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_workspace_chrome_startup_title");
}

#[then("the application title bar reflects Home rather than the inactive part document")]
fn then_workspace_chrome_home_title(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_workspace_chrome_home_title");
}

#[then("the status bar clears document viewport zoom telemetry")]
fn then_workspace_chrome_home_clears_zoom(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_workspace_chrome_home_clears_zoom",
    );
}

#[then("the part's docked panels, ribbon tabs, title bar, and viewport telemetry are restored")]
fn then_workspace_chrome_restores_part_chrome(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_workspace_chrome_restores_part_chrome",
    );
}
