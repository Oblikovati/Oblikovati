// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-panel-visibility` part C (#4307).

use crate::{
    steps::shell::helpers::{set_kv, step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then(
    "the list contains Update, Parameters, Manage, Styles and Standards, Insert, Point Cloud, Layout, Author, iLogic and Content Center"
)]
fn panel_inventory_manage_inventory(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_inventory_manage_inventory",
    );
}

#[then("every listed Manage panel is checked")]
fn panel_inventory_manage_panels_checked(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_inventory_manage_panels_checked",
    );
}

#[given("the 3D Model ribbon is active and docked at the left side")]
fn panel_inventory_dock_model_left(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "panel_inventory_dock_model_left",
    );
}

#[then("the 3D Model ribbon remains active and docked at the left side")]
fn panel_inventory_model_docked_active(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_inventory_model_docked_active",
    );
}

#[when("the user opens Show Panels from the ribbon context menu")]
#[when("the user opens Show Panels in the context menu")]
#[when("the user opens the \"Show Panels\" submenu")]
fn panel_inventory_open_panel_submenu(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "panel_inventory_open_panel_submenu",
    );
}

#[then(
    "the submenu lists Sketch, Primitives, Create, Modify, Explore, Work Features, Pattern, Create Freeform, Surface, Parameters, Simplification, Plastic Part, Measure, Insert, Harness, iPart/Assembly, Simulation, Convert and 3D Print"
)]
fn panel_inventory_model_inventory(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_inventory_model_inventory",
    );
}

#[then("the submenu lists panels from the active 3D Model ribbon")]
fn panel_inventory_active_model_inventory(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_inventory_active_model_inventory",
    );
}

#[then(
    "Sketch, Create, Modify, Explore, Work Features, Pattern, Create Freeform, Surface, Simplification, Simulation, Convert and 3D Print are checked"
)]
fn panel_inventory_model_panels_checked(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_inventory_model_panels_checked",
    );
}

#[then(
    "Primitives, Parameters, Plastic Part, Measure, Insert, Harness and iPart/Assembly are unchecked"
)]
fn panel_inventory_model_panels_unchecked(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_inventory_model_panels_unchecked",
    );
}

#[given("the Primitives panel is hidden and the Modify panel is visible")]
fn panel_inventory_model_panel_defaults(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "panel_inventory_model_panel_defaults",
    );
}

#[when(regex = r"^the user right-clicks the inactive (View|Tools) ribbon tab$")]
fn panel_inventory_right_click_inactive_tab(world: &mut BddWorld, tab: String) {
    set_kv(world, "ribbon_panel_visibility.tab", tab);
    step_op(
        world,
        "ribbon_panel_visibility",
        "panel_inventory_right_click_inactive_tab",
    );
}

#[then("the 3D Model ribbon remains active")]
fn panel_inventory_model_ribbon_active(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_inventory_model_ribbon_active",
    );
}

#[then("a ribbon context menu opens")]
fn panel_inventory_context_menu_opens(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_inventory_context_menu_opens",
    );
}

#[then("Primitives is unchecked and Modify is checked")]
#[given("Modify is checked and Primitives is unchecked")]
#[then("Modify is still checked and Primitives is still unchecked")]
fn panel_inventory_model_panel_states(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "panel_inventory_model_panel_states",
    );
}

#[then("Explore is checked in the submenu")]
fn panel_inventory_explore_is_checked(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_inventory_explore_is_checked",
    );
}

#[then(
    "the selector lists Measure, Material and Appearance, Options, Clipboard, Find, Team Web, and Tutorials"
)]
fn panel_inventory_direct_tools_panel_entries(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_inventory_direct_tools_panel_entries",
    );
}

#[then("the selector does not list User Commands")]
fn panel_inventory_direct_selector_excludes_custom_panel(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_inventory_direct_selector_excludes_custom_panel",
    );
}

#[then("the User Commands panel remains visible on the ribbon")]
fn panel_inventory_custom_panel_remains_visible(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_inventory_custom_panel_remains_visible",
    );
}

#[when("the user clicks the panel selector at the right end of the ribbon")]
#[when("the user clicks the ribbon panel selector")]
#[when("the user clicks the ribbon panel selector again")]
#[when("the user opens the ribbon panel selector")]
#[when("the user clicks the direct panel visibility selector")]
#[when("I click the direct panel selector")]
fn panel_selector_open_selector(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "panel_selector_open_selector",
    );
}

#[then("the 3D Model panel visibility list opens")]
fn panel_selector_model_panel_list_open(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_selector_model_panel_list_open",
    );
}

#[then("the panel visibility list closes")]
fn panel_selector_model_panel_list_closed(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_selector_model_panel_list_closed",
    );
}

#[then("the full 3D Model ribbon remains visible")]
fn panel_selector_full_model_ribbon_visible(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_selector_full_model_ribbon_visible",
    );
}

#[given("the full 3D Model ribbon shows the Modify panel")]
#[given("the expanded 3D Model ribbon shows the Modify panel")]
#[then("the Modify panel remains visible")]
fn panel_selector_modify_panel_visible(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "panel_selector_modify_panel_visible",
    );
}

#[then("the panel list opens with Modify checked")]
fn panel_selector_list_modify_checked(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_selector_list_modify_checked",
    );
}

#[then("the panel list opens with Parameters unchecked")]
fn panel_selector_list_unchecked(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_selector_list_unchecked",
    );
}

#[when("the user selects Parameters in the list")]
#[when("the user selects Parameters again")]
#[when("I select Parameters in the panel list")]
#[when("the user selects Parameters in the panel list")]
fn panel_selector_toggle_selector_parameter(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "panel_selector_toggle_selector_parameter",
    );
}

#[then("the panel list remains open with Parameters checked")]
fn panel_selector_open_parameters_checked(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_selector_open_parameters_checked",
    );
}

#[then("the panel list remains open with Parameters unchecked")]
fn panel_selector_open_parameters_unchecked(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_selector_open_parameters_unchecked",
    );
}

#[then("Parameters is checked and its panel appears in the ribbon")]
fn panel_selector_checked_and_visible(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_selector_checked_and_visible",
    );
}

#[then("Parameters is unchecked and its panel disappears")]
fn panel_selector_unchecked_and_hidden(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_selector_unchecked_and_hidden",
    );
}

#[then("the panel list remains open")]
fn panel_selector_list_stays_open(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_selector_list_stays_open",
    );
}

#[when("the user presses Escape again")]
fn panel_selector_escape_selector(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "panel_selector_escape_selector",
    );
}

#[then("the panel list closes")]
fn panel_selector_list_closes(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_selector_list_closes",
    );
}
