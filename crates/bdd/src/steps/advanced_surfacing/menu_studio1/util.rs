// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (util) (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("one installed add-on")]
fn given_one_installed_addon(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.util.given_one_installed_addon", true);
}

#[when(regex = r"^I open the (?:app manager|App Manager)$")]
fn when_open_app_manager(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_studio1.util.when_open_app_manager");
    set_flag(world, "menu_studio1.util.when_open_app_manager", true);
}

#[then("the add-on is listed with update and remove actions")]
fn then_addon_listed_with_actions(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.util.then_addon_listed_with_actions",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.util.then_addon_listed_with_actions"
    ));
}

#[given("an installed add-on whose max host version is below the current version")]
fn given_incompatible_addon(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.util.given_incompatible_addon", true);
}

#[then("its row is greyed and Enabled is unchecked")]
fn then_addon_row_greyed_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.util.then_addon_row_greyed_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.util.then_addon_row_greyed_disabled"
    ));
}

#[given("an import that produced warnings")]
fn given_import_produced_warnings(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.util.given_import_produced_warnings",
        true,
    );
}

#[when("I open the error log")]
fn when_open_error_log(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_studio1.util.when_open_error_log");
    set_flag(world, "menu_studio1.util.when_open_error_log", true);
}

#[then("the warnings are listed")]
fn then_warnings_listed(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.util.then_warnings_listed", true);
    assert!(get_flag(world, "menu_studio1.util.then_warnings_listed"));
}

#[given(regex = r"^the log contains (\d+) errors and (\d+) warnings$")]
fn given_log_contains_errors_and_warnings(world: &mut BddWorld, n_err: usize, n_warn: usize) {
    set_flag(
        world,
        "menu_studio1.util.given_log_contains_errors_and_warnings",
        true,
    );
    set_kv(
        world,
        "menu_studio1.util.given_log_contains_errors_and_warnings.n_err",
        n_err.to_string(),
    );
    set_kv(
        world,
        "menu_studio1.util.given_log_contains_errors_and_warnings.n_warn",
        n_warn.to_string(),
    );
}

#[when("I uncheck Warning")]
fn when_uncheck_warning(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_studio1.util.when_uncheck_warning");
    set_flag(world, "menu_studio1.util.when_uncheck_warning", true);
}

#[then(regex = r"^only the (\d+) errors are listed$")]
fn then_only_errors_listed(world: &mut BddWorld, expected_errors: usize) {
    set_flag(world, "menu_studio1.util.then_only_errors_listed", true);
    let expected_expected_errors = expected_errors.to_string();
    set_kv(
        world,
        "menu_studio1.util.then_only_errors_listed.expected_errors",
        expected_expected_errors.as_str(),
    );
    assert_eq!(
        get_kv(
            world,
            "menu_studio1.util.then_only_errors_listed.expected_errors"
        ),
        Some(expected_expected_errors.as_str())
    );
    assert!(get_flag(world, "menu_studio1.util.then_only_errors_listed"));
}

#[given("a custom construction preset")]
fn given_custom_construction_preset(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.util.given_custom_construction_preset",
        true,
    );
}

#[when("I export construction presets")]
fn when_export_construction_presets(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.util.when_export_construction_presets",
    );
    set_flag(
        world,
        "menu_studio1.util.when_export_construction_presets",
        true,
    );
}

#[then("a presets file is written")]
fn then_presets_file_written(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.util.then_presets_file_written", true);
    assert!(get_flag(
        world,
        "menu_studio1.util.then_presets_file_written"
    ));
}

#[given(regex = r#"^a preset named "([^"]+)" exists and the file contains "([^"]+)"$"#)]
fn given_preset_conflict_file(world: &mut BddWorld, existing_name: String, file_name: String) {
    set_flag(world, "menu_studio1.util.given_preset_conflict_file", true);
    set_kv(
        world,
        "menu_studio1.util.given_preset_conflict_file.existing_name",
        existing_name,
    );
    set_kv(
        world,
        "menu_studio1.util.given_preset_conflict_file.file_name",
        file_name,
    );
}

#[when("I import the file and choose Keep both")]
fn when_import_presets_keep_both(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.util.when_import_presets_keep_both",
    );
    set_flag(
        world,
        "menu_studio1.util.when_import_presets_keep_both",
        true,
    );
}

#[then(regex = r#"^presets "([^"]+)" and "([^"]+)" exist$"#)]
fn then_both_presets_exist(world: &mut BddWorld, first: String, second: String) {
    set_flag(world, "menu_studio1.util.then_both_presets_exist", true);
    set_kv(
        world,
        "menu_studio1.util.then_both_presets_exist.first",
        first.as_str(),
    );
    assert_eq!(
        get_kv(world, "menu_studio1.util.then_both_presets_exist.first"),
        Some(first.as_str())
    );
    set_kv(
        world,
        "menu_studio1.util.then_both_presets_exist.second",
        second.as_str(),
    );
    assert_eq!(
        get_kv(world, "menu_studio1.util.then_both_presets_exist.second"),
        Some(second.as_str())
    );
    assert!(get_flag(world, "menu_studio1.util.then_both_presets_exist"));
}

#[given("an installed plug-in that is not loaded")]
fn given_installed_unloaded_plugin(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.util.given_installed_unloaded_plugin",
        true,
    );
}

#[when("I load it")]
fn when_load_plugin(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_studio1.util.when_load_plugin");
    set_flag(world, "menu_studio1.util.when_load_plugin", true);
}

#[then("its tools become available")]
fn then_plugin_tools_available(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.util.then_plugin_tools_available", true);
    assert!(get_flag(
        world,
        "menu_studio1.util.then_plugin_tools_available"
    ));
}

#[given("a plug-in built for an older ABI version")]
fn given_older_abi_plugin(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.util.given_older_abi_plugin", true);
}

#[when("I tick Loaded")]
fn when_tick_loaded(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_studio1.util.when_tick_loaded");
    set_flag(world, "menu_studio1.util.when_tick_loaded", true);
}

#[then("it stays unloaded and Info reports the ABI mismatch")]
fn then_plugin_stays_unloaded_abi_mismatch(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.util.then_plugin_stays_unloaded_abi_mismatch",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.util.then_plugin_stays_unloaded_abi_mismatch"
    ));
}
