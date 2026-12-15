// SPDX-License-Identifier: GPL-2.0-only
//! Docking system black-box Cucumber steps (part 1 of 4) (#4307).

use crate::steps::shell::helpers::{set_flag, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Appearance Browser is floating over the workspace")]
fn given_browser_scenarios_appearance_floating(world: &mut BddWorld) {
    set_flag(
        world,
        "docking_system.given_browser_scenarios_appearance_floating",
        true,
    );
}

#[when("the user drags the Appearance Browser title bar to the far right workspace edge")]
fn when_browser_scenarios_dock_appearance_right(world: &mut BddWorld) {
    step_op(
        world,
        "docking_system",
        "when_browser_scenarios_dock_appearance_right",
    );
}

#[given("Appearance Browser is docked on the right")]
fn given_browser_scenarios_appearance_docked(world: &mut BddWorld) {
    set_flag(
        world,
        "docking_system.given_browser_scenarios_appearance_docked",
        true,
    );
}

#[then("Appearance Browser docks along the right edge")]
fn then_browser_scenarios_appearance_on_right(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_browser_scenarios_appearance_on_right",
    );
}

#[then("the Model Browser remains visible on the left")]
fn then_browser_scenarios_model_browser_left(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_browser_scenarios_model_browser_left",
    );
}

#[then("the viewport occupies the space between both browser panels")]
fn then_browser_scenarios_viewport_between_browsers(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_browser_scenarios_viewport_between_browsers",
    );
}

#[then("the viewport remains visible to the left of the dock region")]
fn then_browser_scenarios_viewport_between_browsers_2(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_browser_scenarios_viewport_between_browsers_2",
    );
}

#[then("the active part document remains open")]
fn then_browser_scenarios_active_part_remains(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_browser_scenarios_active_part_remains",
    );
}

#[when("the user drags the shared boundary toward the viewport to widen Appearance Browser")]
fn when_browser_scenarios_widen_appearance(world: &mut BddWorld) {
    step_op(
        world,
        "docking_system",
        "when_browser_scenarios_widen_appearance",
    );
}

#[then("Appearance Browser becomes wider")]
fn then_browser_scenarios_appearance_wider(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_browser_scenarios_appearance_wider",
    );
}

#[then("the view orientation control remains visible in the viewport")]
fn then_browser_scenarios_orientation_visible(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_browser_scenarios_orientation_visible",
    );
}

#[when("the user restores the boundary to its earlier position")]
fn when_browser_scenarios_restore_appearance_boundary(world: &mut BddWorld) {
    step_op(
        world,
        "docking_system",
        "when_browser_scenarios_restore_appearance_boundary",
    );
}

#[then("the docked panel and viewport return to their earlier proportions")]
fn then_browser_scenarios_appearance_proportions_restored(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_browser_scenarios_appearance_proportions_restored",
    );
}

#[given("Material Browser is floating over the workspace")]
fn given_browser_scenarios_material_floating(world: &mut BddWorld) {
    set_flag(
        world,
        "docking_system.given_browser_scenarios_material_floating",
        true,
    );
}

#[when("the user drags the Material Browser title bar onto the Appearance Browser tab strip")]
fn when_browser_scenarios_join_browser_tabs(world: &mut BddWorld) {
    step_op(
        world,
        "docking_system",
        "when_browser_scenarios_join_browser_tabs",
    );
}

#[then("both browsers occupy one right-side dock region as tabs")]
fn then_browser_scenarios_browsers_share_dock(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_browser_scenarios_browsers_share_dock",
    );
}

#[then("Appearance Browser returns as a tab in the right dock region")]
fn then_browser_scenarios_browsers_share_dock_2(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_browser_scenarios_browsers_share_dock_2",
    );
}

#[then("one browser is active while the other remains available")]
fn then_browser_scenarios_one_browser_active(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_browser_scenarios_one_browser_active",
    );
}

#[when("the user selects the Appearance Browser tab")]
fn when_browser_scenarios_select_appearance(world: &mut BddWorld) {
    step_op(
        world,
        "docking_system",
        "when_browser_scenarios_select_appearance",
    );
}

#[when("the user selects the Material Browser tab")]
fn when_browser_scenarios_select_material(world: &mut BddWorld) {
    step_op(
        world,
        "docking_system",
        "when_browser_scenarios_select_material",
    );
}

#[then("Appearance Browser contents become visible in the dock region")]
fn then_browser_scenarios_appearance_contents(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_browser_scenarios_appearance_contents",
    );
}

#[then("Material Browser contents become visible in the dock region")]
fn then_browser_scenarios_material_contents(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_browser_scenarios_material_contents",
    );
}

#[when("the user selects Appearance Browser and closes it from its panel controls")]
fn when_browser_scenarios_close_appearance(world: &mut BddWorld) {
    step_op(
        world,
        "docking_system",
        "when_browser_scenarios_close_appearance",
    );
}

#[then("Appearance Browser is removed from the tab group")]
fn then_browser_scenarios_appearance_closed(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_browser_scenarios_appearance_closed",
    );
}

#[then("Material Browser remains visible in the right dock region")]
fn then_browser_scenarios_material_remains(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_browser_scenarios_material_remains",
    );
}

#[when("the user opens View and then User Interface")]
fn when_browser_scenarios_open_view_interface(world: &mut BddWorld) {
    step_op(
        world,
        "docking_system",
        "when_browser_scenarios_open_view_interface",
    );
}

#[when("the user selects Appearance Browser")]
fn when_browser_scenarios_restore_appearance(world: &mut BddWorld) {
    step_op(
        world,
        "docking_system",
        "when_browser_scenarios_restore_appearance",
    );
}

#[then("a single tab bar contains both browser tabs")]
fn then_browser_scenarios_browser_tabs_share_one_bar(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_browser_scenarios_browser_tabs_share_one_bar",
    );
}

#[then("the panel presents appearance choices without a second browser tab bar")]
fn then_browser_scenarios_appearance_has_no_nested_tabs(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_browser_scenarios_appearance_has_no_nested_tabs",
    );
}

#[then("the panel presents material choices without a second browser tab bar")]
fn then_browser_scenarios_material_has_no_nested_tabs(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_browser_scenarios_material_has_no_nested_tabs",
    );
}

#[given("`fixtures/cad/docking-visible-solid-current.opd` is open in the MCAD Software")]
fn given_dock_menu_steps_open_native_part(world: &mut BddWorld) {
    set_flag(
        world,
        "docking_system.given_dock_menu_steps_open_native_part",
        true,
    );
}

#[given("Model is docked and Log is closed")]
fn given_dock_menu_steps_model_docked_log_closed(world: &mut BddWorld) {
    set_flag(
        world,
        "docking_system.given_dock_menu_steps_model_docked_log_closed",
        true,
    );
}

#[when("the user clicks the plus button in the Model dock tab bar")]
fn when_dock_menu_steps_open_model_menu(world: &mut BddWorld) {
    step_op(
        world,
        "docking_system",
        "when_dock_menu_steps_open_model_menu",
    );
}

#[then("the panel menu offers Log Panel, Favorites, Material Browser and Appearance Browser")]
fn then_dock_menu_steps_panel_menu_offers_windows(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_dock_menu_steps_panel_menu_offers_windows",
    );
}

#[when("the user chooses Log Panel from that menu")]
fn when_dock_menu_steps_choose_log(world: &mut BddWorld) {
    step_op(world, "docking_system", "when_dock_menu_steps_choose_log");
}

#[then("Log is available beside Model in the same dock tab bar")]
fn then_dock_menu_steps_log_beside_model(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_dock_menu_steps_log_beside_model",
    );
}
