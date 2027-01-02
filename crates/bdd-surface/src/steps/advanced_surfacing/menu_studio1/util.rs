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
