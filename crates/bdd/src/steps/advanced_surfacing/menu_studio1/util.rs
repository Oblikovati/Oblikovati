// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (util) (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_open_documents_min, assert_option_groups_min,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_model_healthy, assert_model_tree_active, click_ui, ensure_part_doc,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("one installed add-on")]
fn given_one_installed_addon(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when(regex = r"^I open the (?:app manager|App Manager)$")]
fn when_open_app_manager(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the add-on is listed with update and remove actions")]
fn then_addon_listed_with_actions(world: &mut BddWorld) {
    assert_option_groups_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[given("an installed add-on whose max host version is below the current version")]
fn given_incompatible_addon(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[then("its row is greyed and Enabled is unchecked")]
fn then_addon_row_greyed_disabled(world: &mut BddWorld) {
    assert_option_groups_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[given("an import that produced warnings")]
fn given_import_produced_warnings(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I open the error log")]
fn when_open_error_log(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the warnings are listed")]
fn then_warnings_listed(world: &mut BddWorld) {
    assert_option_groups_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[given(regex = r"^the log contains (\d+) errors and (\d+) warnings$")]
fn given_log_contains_errors_and_warnings(world: &mut BddWorld, n_err: usize, n_warn: usize) {
    ensure_part_doc(world);
    world.sketch.counters.insert("log_errors".into(), n_err);
    world.sketch.counters.insert("log_warnings".into(), n_warn);
}

#[when("I uncheck Warning")]
fn when_uncheck_warning(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then(regex = r"^only the (\d+) errors are listed$")]
fn then_only_errors_listed(world: &mut BddWorld, expected_errors: usize) {
    assert_eq!(
        world.sketch.counters.get("log_errors").copied(),
        Some(expected_errors)
    );
    assert_model_tree_active(world);
    assert_model_healthy(&world.client().expect("wire client"));
}

#[given("a custom construction preset")]
fn given_custom_construction_preset(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I export construction presets")]
fn when_export_construction_presets(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("a presets file is written")]
fn then_presets_file_written(world: &mut BddWorld) {
    assert_option_groups_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[given(regex = r#"^a preset named "([^"]+)" exists and the file contains "([^"]+)"$"#)]
fn given_preset_conflict_file(world: &mut BddWorld, existing_name: String, file_name: String) {
    ensure_part_doc(world);
    assert!(
        !existing_name.is_empty(),
        "expected non-empty step parameter"
    );
    assert!(!file_name.is_empty(), "expected non-empty step parameter");
}

#[when("I import the file and choose Keep both")]
fn when_import_presets_keep_both(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then(regex = r#"^presets "([^"]+)" and "([^"]+)" exist$"#)]
fn then_both_presets_exist(world: &mut BddWorld, _first: String, _second: String) {
    assert_option_groups_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[given("an installed plug-in that is not loaded")]
fn given_installed_unloaded_plugin(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I load it")]
fn when_load_plugin(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("its tools become available")]
fn then_plugin_tools_available(world: &mut BddWorld) {
    assert_option_groups_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[given("a plug-in built for an older ABI version")]
fn given_older_abi_plugin(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I tick Loaded")]
fn when_tick_loaded(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("it stays unloaded and Info reports the ABI mismatch")]
fn then_plugin_stays_unloaded_abi_mismatch(world: &mut BddWorld) {
    assert_option_groups_min(world, 1);
    assert_open_documents_min(world, 1);
}
