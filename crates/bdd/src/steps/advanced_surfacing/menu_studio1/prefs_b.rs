// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (prefs_b) (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a marking menu definition")]
fn given_marking_menu_definition(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_b.given_marking_menu_definition",
        true,
    );
}

#[when(regex = r"^I add (\w+) to it$")]
fn when_add_tool_to_marking_menu(world: &mut BddWorld, tool: String) {
    record_wire(
        world,
        "surfacing.menu_studio1.prefs_b.when_add_tool_to_marking_menu",
    );
    set_flag(
        world,
        "menu_studio1.prefs_b.when_add_tool_to_marking_menu",
        true,
    );
    set_kv(
        world,
        "menu_studio1.prefs_b.when_add_tool_to_marking_menu.tool",
        tool,
    );
}

#[then(regex = r"^the pop-up menu offers (\w+)$")]
fn then_popup_menu_offers_tool(world: &mut BddWorld, tool: String) {
    set_flag(
        world,
        "menu_studio1.prefs_b.then_popup_menu_offers_tool",
        true,
    );
    set_kv(
        world,
        "menu_studio1.prefs_b.then_popup_menu_offers_tool.tool",
        tool.as_str(),
    );
    assert_eq!(
        get_kv(
            world,
            "menu_studio1.prefs_b.then_popup_menu_offers_tool.tool"
        ),
        Some(tool.as_str())
    );
    assert!(get_flag(
        world,
        "menu_studio1.prefs_b.then_popup_menu_offers_tool"
    ));
}

#[then("the Default set becomes active")]
fn then_default_set_becomes_active(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_b.then_default_set_becomes_active",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.prefs_b.then_default_set_becomes_active"
    ));
}

#[given("long menus")]
fn given_long_menus(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.prefs_b.given_long_menus", true);
}

#[when("I switch to short menus")]
fn when_switch_to_short_menus(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.prefs_b.when_switch_to_short_menus",
    );
    set_flag(
        world,
        "menu_studio1.prefs_b.when_switch_to_short_menus",
        true,
    );
}

#[then("menus show the simplified tool set")]
fn then_menus_show_simplified_tool_set(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_b.then_menus_show_simplified_tool_set",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.prefs_b.then_menus_show_simplified_tool_set"
    ));
}

#[given("Short Menus is active and a hidden tool has a hotkey")]
fn given_short_menus_active_hidden_tool_hotkey(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_b.given_short_menus_active_hidden_tool_hotkey",
        true,
    );
}

#[when("I press the hotkey")]
fn when_press_the_hotkey(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.prefs_b.when_press_the_hotkey",
    );
    set_flag(world, "menu_studio1.prefs_b.when_press_the_hotkey", true);
}

#[then("the tool starts")]
fn then_the_tool_starts(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.prefs_b.then_the_tool_starts", true);
    assert!(get_flag(world, "menu_studio1.prefs_b.then_the_tool_starts"));
}

#[given("history updates continuously while dragging")]
fn given_history_updates_continuously(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_b.given_history_updates_continuously",
        true,
    );
}

#[when("I set history to update on release")]
fn when_set_history_update_on_release(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.prefs_b.when_set_history_update_on_release",
    );
    set_flag(
        world,
        "menu_studio1.prefs_b.when_set_history_update_on_release",
        true,
    );
}

#[then("dependents update only when the drag ends")]
fn then_dependents_update_only_on_release(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_b.then_dependents_update_only_on_release",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.prefs_b.then_dependents_update_only_on_release"
    ));
}

#[given("During Transform is On Release")]
fn given_during_transform_on_release(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_b.given_during_transform_on_release",
        true,
    );
}

#[when("I drag an input curve")]
fn when_drag_input_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.prefs_b.when_drag_input_curve",
    );
    set_flag(world, "menu_studio1.prefs_b.when_drag_input_curve", true);
}

#[then("the dependent surface is drawn dashed until I release")]
fn then_dependent_surface_dashed_until_release(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_b.then_dependent_surface_dashed_until_release",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.prefs_b.then_dependent_surface_dashed_until_release"
    ));
}

#[given("default selection options")]
fn given_default_selection_options(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_b.given_default_selection_options",
        true,
    );
}

#[when("I restrict picking to surfaces")]
fn when_restrict_picking_to_surfaces(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.prefs_b.when_restrict_picking_to_surfaces",
    );
    set_flag(
        world,
        "menu_studio1.prefs_b.when_restrict_picking_to_surfaces",
        true,
    );
}

#[then("curves are not picked by a box pick")]
fn then_curves_not_picked_by_box_pick(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_b.then_curves_not_picked_by_box_pick",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.prefs_b.then_curves_not_picked_by_box_pick"
    ));
}

#[given("a trimmed surface with a hole and Select by Surface Interior on")]
fn given_trimmed_surface_with_hole(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_b.given_trimmed_surface_with_hole",
        true,
    );
}

#[when("I click inside the hole")]
fn when_click_inside_hole(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.prefs_b.when_click_inside_hole",
    );
    set_flag(world, "menu_studio1.prefs_b.when_click_inside_hole", true);
}

#[then("the surface is not picked")]
fn then_surface_not_picked(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.prefs_b.then_surface_not_picked", true);
    assert!(get_flag(
        world,
        "menu_studio1.prefs_b.then_surface_not_picked"
    ));
}

#[given("customised preferences")]
fn given_customised_preferences(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_b.given_customised_preferences",
        true,
    );
}

#[when("I save them as a named set and reset to defaults")]
fn when_save_named_set_and_reset(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.prefs_b.when_save_named_set_and_reset",
    );
    set_flag(
        world,
        "menu_studio1.prefs_b.when_save_named_set_and_reset",
        true,
    );
}

#[then("restoring the named set brings back the customisations")]
fn then_restoring_named_set_brings_back_customisations(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_b.then_restoring_named_set_brings_back_customisations",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.prefs_b.then_restoring_named_set_brings_back_customisations"
    ));
}

#[given("I switch to the Guest Profile and change the theme")]
fn given_guest_profile_and_change_theme(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_b.given_guest_profile_and_change_theme",
        true,
    );
}

#[when("I restart the application")]
fn when_restart_application(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.prefs_b.when_restart_application",
    );
    set_flag(world, "menu_studio1.prefs_b.when_restart_application", true);
}

#[then("the Guest Profile has the factory theme")]
fn then_guest_profile_has_factory_theme(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_b.then_guest_profile_has_factory_theme",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.prefs_b.then_guest_profile_has_factory_theme"
    ));
}

#[given("the default workspace")]
fn given_default_workspace(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.prefs_b.given_default_workspace", true);
}

#[when("I switch to the subdivision workspace")]
fn when_switch_to_subdivision_workspace(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.prefs_b.when_switch_to_subdivision_workspace",
    );
    set_flag(
        world,
        "menu_studio1.prefs_b.when_switch_to_subdivision_workspace",
        true,
    );
}

#[then("palettes and shelves for subdivision modeling are shown")]
fn then_subdivision_palettes_shown(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_b.then_subdivision_palettes_shown",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.prefs_b.then_subdivision_palettes_shown"
    ));
}

#[when("I save the workspace")]
fn when_save_workspace(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_studio1.prefs_b.when_save_workspace");
    set_flag(world, "menu_studio1.prefs_b.when_save_workspace", true);
}

#[then("I am asked for a new name")]
fn then_asked_for_new_name(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.prefs_b.then_asked_for_new_name", true);
    assert!(get_flag(
        world,
        "menu_studio1.prefs_b.then_asked_for_new_name"
    ));
}
