// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (util) (#4304).

use crate::{
    steps::{
        advanced_surfacing::{
            shared::click_ui_widget,
            tool_windows::{enter, open_tool},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::path::PathBuf;

/// The number of rows with `severity` in the list of the error log.
fn log_rows(world: &BddWorld, severity: &str) -> usize {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let rows = nodes.iter().filter(|node| node.role == "list item");
    rows.filter(|row| row.name.starts_with(severity)).count()
}

fn save_preset(world: &mut BddWorld, name: &str, tolerance_mm: &str) {
    open_tool(world, "Construction Options");
    enter(world, "Positional Tolerance", tolerance_mm);
    enter(world, "Preset Name", name);
    click_ui_widget(world, "Save Preset");
}

fn presets_file(world: &mut BddWorld) -> PathBuf {
    let folder = world.ensure_scratch_dir().expect("scenario scratch dir");
    folder.join("construction_presets.json")
}

fn export_presets(world: &mut BddWorld) {
    open_tool(world, "Export Construction Presets");
    let path = presets_file(world).to_string_lossy().into_owned();
    enter(world, "File Name", &path);
}

#[given("one installed add-on")]
fn given_one_installed_addon(world: &mut BddWorld) {
    open_tool(world, "App Store Manager");
    expect::text_shown(world, &["SurfaceTools", "1.2"]);
    click_ui_widget(world, "Close");
}

#[when(regex = r"^I open the (?:app manager|App Manager)$")]
fn when_open_app_manager(world: &mut BddWorld) {
    open_tool(world, "App Store Manager");
}

#[then("the add-on is listed with update and remove actions")]
fn then_addon_listed_with_actions(world: &mut BddWorld) {
    expect::text_shown(world, &["SurfaceTools"]);
    expect::widget_enabled(world, &["Update", "Remove"], true);
}

#[given("an installed add-on whose max host version is below the current version")]
fn given_incompatible_addon(world: &mut BddWorld) {
    open_tool(world, "App Store Manager");
    expect::text_shown(world, &["LegacyTool"]);
    click_ui_widget(world, "Close");
}

#[then("its row is greyed and Enabled is unchecked")]
fn then_addon_row_greyed_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["LegacyTool"], false);
    expect::widget_checked(world, &["Enabled"], false);
}

#[given("an import that produced warnings")]
fn given_import_produced_warnings(world: &mut BddWorld) {
    open_tool(world, "Error Log");
    assert!(
        log_rows(world, "Warning") > 0,
        "expected a warning in the log"
    );
    click_ui_widget(world, "Close");
}

#[when("I open the error log")]
fn when_open_error_log(world: &mut BddWorld) {
    open_tool(world, "Error Log");
}

#[then("the warnings are listed")]
fn then_warnings_listed(world: &mut BddWorld) {
    assert!(log_rows(world, "Warning") > 0, "expected the warnings");
}

#[given(regex = r"^the log contains (\d+) errors and (\d+) warnings$")]
fn given_log_contains_errors_and_warnings(world: &mut BddWorld, n_err: usize, n_warn: usize) {
    open_tool(world, "Error Log");
    let rows = ["Error", "Warning"].map(|severity| log_rows(world, severity));
    assert_eq!(rows, [n_err, n_warn], "errors and warnings in the log");
}

#[when("I uncheck Warning")]
fn when_uncheck_warning(world: &mut BddWorld) {
    click_ui_widget(world, "Warning");
}

#[then(regex = r"^only the (\d+) errors are listed$")]
fn then_only_errors_listed(world: &mut BddWorld, expected_errors: usize) {
    let rows = ["Error", "Warning"].map(|severity| log_rows(world, severity));
    assert_eq!(rows, [expected_errors, 0], "errors and warnings in the log");
}

#[given("a custom construction preset")]
fn given_custom_construction_preset(world: &mut BddWorld) {
    save_preset(world, "Custom", "0.001");
}

#[when("I export construction presets")]
fn when_export_construction_presets(world: &mut BddWorld) {
    export_presets(world);
}

#[then("a presets file is written")]
fn then_presets_file_written(world: &mut BddWorld) {
    let path = presets_file(world);
    let text = std::fs::read_to_string(&path);
    let text = text.unwrap_or_else(|e| panic!("presets file {}: {e}", path.display()));
    assert!(
        text.contains("Custom") && text.contains("0.001"),
        "expected the preset \"Custom\" with 0.001 mm, got {text:?}"
    );
}

#[given(regex = r#"^a preset named "([^"]+)" exists and the file contains "([^"]+)"$"#)]
fn given_preset_conflict_file(world: &mut BddWorld, existing_name: String, file_name: String) {
    save_preset(world, &file_name, "0.002");
    export_presets(world);
    assert_eq!(
        existing_name, file_name,
        "the scenario needs a name conflict"
    );
}

#[when("I import the file and choose Keep both")]
fn when_import_presets_keep_both(world: &mut BddWorld) {
    open_tool(world, "Import Construction Presets");
    let path = presets_file(world).to_string_lossy().into_owned();
    enter(world, "File Name", &path);
    click_ui_widget(world, "Keep both");
}

#[then(regex = r#"^presets "([^"]+)" and "([^"]+)" exist$"#)]
fn then_both_presets_exist(world: &mut BddWorld, first: String, second: String) {
    open_tool(world, "Construction Options");
    expect::text_shown(world, &[&first, &second]);
}
