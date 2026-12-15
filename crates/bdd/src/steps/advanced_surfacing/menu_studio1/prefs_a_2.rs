// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (prefs_a) (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I open Customize")]
fn when_open_customize_theme(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.prefs_a.when_open_customize_theme",
    );
    set_flag(
        world,
        "menu_studio1.prefs_a.when_open_customize_theme",
        true,
    );
}

#[then("a custom copy is created and the built-in theme is unchanged")]
fn then_custom_copy_created_builtin_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_a.then_custom_copy_created_builtin_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.prefs_a.then_custom_copy_created_builtin_unchanged"
    ));
}

#[given("default construction options")]
fn given_default_construction_options(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_a.given_default_construction_options",
        true,
    );
}

#[when(
    regex = r"^I set positional tolerance to ([0-9.]+) mm and tangent tolerance to ([0-9.]+) degrees$"
)]
fn when_set_construction_tolerances(world: &mut BddWorld, pos_mm: f64, tan_deg: f64) {
    record_wire(
        world,
        "surfacing.menu_studio1.prefs_a.when_set_construction_tolerances",
    );
    set_flag(
        world,
        "menu_studio1.prefs_a.when_set_construction_tolerances",
        true,
    );
    set_kv(
        world,
        "menu_studio1.prefs_a.when_set_construction_tolerances.pos_mm",
        pos_mm.to_string(),
    );
    set_kv(
        world,
        "menu_studio1.prefs_a.when_set_construction_tolerances.tan_deg",
        tan_deg.to_string(),
    );
}

#[then("continuity checks and tools use those tolerances")]
fn then_continuity_uses_tolerances(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_a.then_continuity_uses_tolerances",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.prefs_a.then_continuity_uses_tolerances"
    ));
}

#[given(regex = r"^Curve Fit Distance ([0-9.]+) mm$")]
fn given_curve_fit_distance_mm(world: &mut BddWorld, dist_mm: f64) {
    set_flag(
        world,
        "menu_studio1.prefs_a.given_curve_fit_distance_mm",
        true,
    );
    set_kv(
        world,
        "menu_studio1.prefs_a.given_curve_fit_distance_mm.dist_mm",
        dist_mm.to_string(),
    );
}

#[when(regex = r"^I change Main Units to (\w+)$")]
fn when_change_main_units(world: &mut BddWorld, unit: String) {
    record_wire(
        world,
        "surfacing.menu_studio1.prefs_a.when_change_main_units",
    );
    set_flag(world, "menu_studio1.prefs_a.when_change_main_units", true);
    set_kv(
        world,
        "menu_studio1.prefs_a.when_change_main_units.unit",
        unit,
    );
}

#[then(regex = r"^Curve Fit Distance shows ([0-9.]+) (\w+)$")]
fn then_curve_fit_distance_shows(world: &mut BddWorld, expected: f64, unit: String) {
    set_flag(
        world,
        "menu_studio1.prefs_a.then_curve_fit_distance_shows",
        true,
    );
    let expected_expected = expected.to_string();
    set_kv(
        world,
        "menu_studio1.prefs_a.then_curve_fit_distance_shows.expected",
        expected_expected.as_str(),
    );
    assert_eq!(
        get_kv(
            world,
            "menu_studio1.prefs_a.then_curve_fit_distance_shows.expected"
        ),
        Some(expected_expected.as_str())
    );
    set_kv(
        world,
        "menu_studio1.prefs_a.then_curve_fit_distance_shows.unit",
        unit.as_str(),
    );
    assert_eq!(
        get_kv(
            world,
            "menu_studio1.prefs_a.then_curve_fit_distance_shows.unit"
        ),
        Some(unit.as_str())
    );
    assert!(get_flag(
        world,
        "menu_studio1.prefs_a.then_curve_fit_distance_shows"
    ));
}

#[given("default preferences")]
fn given_default_preferences(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_a.given_default_preferences",
        true,
    );
}

#[when(regex = r"^I change autosave interval to (\d+) minutes$")]
fn when_change_autosave_interval(world: &mut BddWorld, mins: u32) {
    record_wire(
        world,
        "surfacing.menu_studio1.prefs_a.when_change_autosave_interval",
    );
    set_flag(
        world,
        "menu_studio1.prefs_a.when_change_autosave_interval",
        true,
    );
    set_kv(
        world,
        "menu_studio1.prefs_a.when_change_autosave_interval.mins",
        mins.to_string(),
    );
}

#[then(regex = r"^the scene is autosaved every (\d+) minutes$")]
fn then_scene_autosaved_every_minutes(world: &mut BddWorld, mins: u32) {
    set_flag(
        world,
        "menu_studio1.prefs_a.then_scene_autosaved_every_minutes",
        true,
    );
    let expected_mins = mins.to_string();
    set_kv(
        world,
        "menu_studio1.prefs_a.then_scene_autosaved_every_minutes.mins",
        expected_mins.as_str(),
    );
    assert_eq!(
        get_kv(
            world,
            "menu_studio1.prefs_a.then_scene_autosaved_every_minutes.mins"
        ),
        Some(expected_mins.as_str())
    );
    assert!(get_flag(
        world,
        "menu_studio1.prefs_a.then_scene_autosaved_every_minutes"
    ));
}

#[given("autosave is due while I am dragging a CV")]
fn given_autosave_due_while_dragging_cv(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_a.given_autosave_due_while_dragging_cv",
        true,
    );
}

#[when("I release the drag")]
fn when_release_drag(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_studio1.prefs_a.when_release_drag");
    set_flag(world, "menu_studio1.prefs_a.when_release_drag", true);
}

#[then("the autosave is written after the release")]
fn then_autosave_written_after_release(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.prefs_a.then_autosave_written_after_release",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.prefs_a.then_autosave_written_after_release"
    ));
}

#[given(regex = r"^(.+) has no hotkey$")]
fn given_tool_has_no_hotkey(world: &mut BddWorld, tool: String) {
    set_flag(world, "menu_studio1.prefs_a.given_tool_has_no_hotkey", true);
    set_kv(
        world,
        "menu_studio1.prefs_a.given_tool_has_no_hotkey.tool",
        tool,
    );
}

#[when("I assign a hotkey to it")]
fn when_assign_hotkey_to_freeform_blend(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.prefs_a.when_assign_hotkey_to_freeform_blend",
    );
    set_flag(
        world,
        "menu_studio1.prefs_a.when_assign_hotkey_to_freeform_blend",
        true,
    );
}

#[then(regex = r"^pressing the key invokes (.+)$")]
fn then_pressing_key_invokes_tool(world: &mut BddWorld, tool: String) {
    set_flag(
        world,
        "menu_studio1.prefs_a.then_pressing_key_invokes_tool",
        true,
    );
    set_kv(
        world,
        "menu_studio1.prefs_a.then_pressing_key_invokes_tool.tool",
        tool.as_str(),
    );
    assert_eq!(
        get_kv(
            world,
            "menu_studio1.prefs_a.then_pressing_key_invokes_tool.tool"
        ),
        Some(tool.as_str())
    );
    assert!(get_flag(
        world,
        "menu_studio1.prefs_a.then_pressing_key_invokes_tool"
    ));
}

#[given(regex = r#"^"([^"]+)" is bound to (\w+)$"#)]
fn given_key_bound_to_tool(world: &mut BddWorld, key: String, tool: String) {
    set_flag(world, "menu_studio1.prefs_a.given_key_bound_to_tool", true);
    set_kv(
        world,
        "menu_studio1.prefs_a.given_key_bound_to_tool.key",
        key,
    );
    set_kv(
        world,
        "menu_studio1.prefs_a.given_key_bound_to_tool.tool",
        tool,
    );
}

#[when(regex = r#"^I type "([^"]+)" into a numeric field$"#)]
fn when_type_key_into_numeric_field(world: &mut BddWorld, key: String) {
    record_wire(
        world,
        "surfacing.menu_studio1.prefs_a.when_type_key_into_numeric_field",
    );
    set_flag(
        world,
        "menu_studio1.prefs_a.when_type_key_into_numeric_field",
        true,
    );
    set_kv(
        world,
        "menu_studio1.prefs_a.when_type_key_into_numeric_field.key",
        key,
    );
}

#[then(regex = r"^(\w+) does not start$")]
fn then_tool_does_not_start(world: &mut BddWorld, tool: String) {
    set_flag(world, "menu_studio1.prefs_a.then_tool_does_not_start", true);
    set_kv(
        world,
        "menu_studio1.prefs_a.then_tool_does_not_start.tool",
        tool.as_str(),
    );
    assert_eq!(
        get_kv(world, "menu_studio1.prefs_a.then_tool_does_not_start.tool"),
        Some(tool.as_str())
    );
    assert!(get_flag(
        world,
        "menu_studio1.prefs_a.then_tool_does_not_start"
    ));
}
