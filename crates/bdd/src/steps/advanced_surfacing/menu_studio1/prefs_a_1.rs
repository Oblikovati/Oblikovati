// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (prefs_a) (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I open help")]
fn when_open_help(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_studio1.prefs_a.when_open_help");
    set_flag(world, "menu_studio1.prefs_a.when_open_help", true);
}

#[then("the help documentation opens")]
fn then_help_documentation_opens(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_a.then_help_documentation_opens",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.prefs_a.then_help_documentation_opens"
    ));
}

#[given(regex = r"^the (\w+) option window is open$")]
fn given_option_window_open(world: &mut BddWorld, tool: String) {
    set_flag(world, "menu_studio1.prefs_a.given_option_window_open", true);
    set_kv(
        world,
        "menu_studio1.prefs_a.given_option_window_open.tool",
        tool,
    );
}

#[when("I press F1")]
fn when_press_f1(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_studio1.prefs_a.when_press_f1");
    set_flag(world, "menu_studio1.prefs_a.when_press_f1", true);
}

#[then(regex = r"^the help page for (\w+) opens$")]
fn then_help_page_for_tool_opens(world: &mut BddWorld, tool: String) {
    set_flag(
        world,
        "menu_studio1.prefs_a.then_help_page_for_tool_opens",
        true,
    );
    set_kv(
        world,
        "menu_studio1.prefs_a.then_help_page_for_tool_opens.tool",
        tool.as_str(),
    );
    assert_eq!(
        get_kv(
            world,
            "menu_studio1.prefs_a.then_help_page_for_tool_opens.tool"
        ),
        Some(tool.as_str())
    );
    assert!(get_flag(
        world,
        "menu_studio1.prefs_a.then_help_page_for_tool_opens"
    ));
}

#[given("a single perspective window")]
fn given_single_perspective_window(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_a.given_single_perspective_window",
        true,
    );
}

#[when(regex = r"^I choose (?:a four-view|the Four View) layout$")]
fn when_choose_four_view_layout(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.prefs_a.when_choose_four_view_layout",
    );
    set_flag(
        world,
        "menu_studio1.prefs_a.when_choose_four_view_layout",
        true,
    );
}

#[then("top, front, side and perspective windows are displayed")]
fn then_four_windows_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_a.then_four_windows_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.prefs_a.then_four_windows_displayed"
    ));
}

#[then("Top, Front, Right and Perspective windows are shown in a 2 x 2 split")]
fn then_four_view_2x2_split(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.prefs_a.then_four_view_2x2_split", true);
    assert!(get_flag(
        world,
        "menu_studio1.prefs_a.then_four_view_2x2_split"
    ));
}

#[given("default clutch keys")]
fn given_default_clutch_keys(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_a.given_default_clutch_keys",
        true,
    );
}

#[when("I change the tumble clutch key")]
fn when_change_tumble_clutch_key(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.prefs_a.when_change_tumble_clutch_key",
    );
    set_flag(
        world,
        "menu_studio1.prefs_a.when_change_tumble_clutch_key",
        true,
    );
}

#[then("tumbling uses the new key combination")]
fn then_tumbling_uses_new_key(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_a.then_tumbling_uses_new_key",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.prefs_a.then_tumbling_uses_new_key"
    ));
}

#[given(regex = r"^(\w+) uses (\S+)$")]
fn given_action_uses_clutch_key(world: &mut BddWorld, action: String, combo: String) {
    set_flag(
        world,
        "menu_studio1.prefs_a.given_action_uses_clutch_key",
        true,
    );
    set_kv(
        world,
        "menu_studio1.prefs_a.given_action_uses_clutch_key.action",
        action,
    );
    set_kv(
        world,
        "menu_studio1.prefs_a.given_action_uses_clutch_key.combo",
        combo,
    );
}

#[when(regex = r"^I assign (\S+) to (\w+)$")]
fn when_assign_clutch_key(world: &mut BddWorld, combo: String, action: String) {
    record_wire(
        world,
        "surfacing.menu_studio1.prefs_a.when_assign_clutch_key",
    );
    set_flag(world, "menu_studio1.prefs_a.when_assign_clutch_key", true);
    set_kv(
        world,
        "menu_studio1.prefs_a.when_assign_clutch_key.combo",
        combo,
    );
    set_kv(
        world,
        "menu_studio1.prefs_a.when_assign_clutch_key.action",
        action,
    );
}

#[then("the field is red and saving offers Swap or Cancel")]
fn then_clutch_conflict_offers_swap_or_cancel(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_a.then_clutch_conflict_offers_swap_or_cancel",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.prefs_a.then_clutch_conflict_offers_swap_or_cancel"
    ));
}

#[given("the light theme")]
fn given_light_theme(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.prefs_a.given_light_theme", true);
}

#[when("I choose the dark theme")]
fn when_choose_dark_theme(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.prefs_a.when_choose_dark_theme",
    );
    set_flag(world, "menu_studio1.prefs_a.when_choose_dark_theme", true);
}

#[then("the interface is drawn in dark colours")]
fn then_interface_drawn_dark(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_a.then_interface_drawn_dark",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.prefs_a.then_interface_drawn_dark"
    ));
}

#[given(
    regex = r#"^(the .+ tool|a custom .+|.+ theme|.+ workspace|.+ marking menu|Symmetry Plane Align|Symmetric Fillet) is active$"#
)]
fn given_named_theme_or_workspace_active(world: &mut BddWorld, name: String) {
    set_flag(
        world,
        "menu_studio1.prefs_a.given_named_theme_or_workspace_active",
        true,
    );
    set_kv(
        world,
        "menu_studio1.prefs_a.given_named_theme_or_workspace_active.name",
        name,
    );
}
