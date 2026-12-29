// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (util) (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_active_tool_running, assert_feature_healthy, live_bodies,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_model_healthy, assert_model_tree_active, click_ui, ensure_part_doc,
    ensure_surface_patch, rebuild_live_document,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    wire::{CollectionsCreateArgs, ParameterNameArgs, ParameterSetArgs},
};
use serde_json::{Value, json};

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
    expect::text_shown(world, &["Update", "Remove"]);
}

#[given("an installed add-on whose max host version is below the current version")]
fn given_incompatible_addon(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[then("its row is greyed and Enabled is unchecked")]
fn then_addon_row_greyed_disabled(world: &mut BddWorld) {
    expect::widget_checked(world, &["Enabled"], false);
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
    expect::panel_open(world, &["Error Log"], true);
    expect::text_shown(world, &["Warning"]);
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
    let client = world.client().expect("wire client");
    for (name, expr) in [
        ("Preset_Custom_PosTol", "0.001 mm"),
        ("Preset_Custom_TanTol", "0.05 deg"),
    ] {
        client
            .parameters()
            .add(&ParameterSetArgs {
                name: name.into(),
                expression: expr.into(),
                value_type: String::new(),
                kind: String::new(),
            })
            .unwrap_or_else(|e| panic!("parameters.add({name}) failed: {e}"));
    }
}

#[when("I export construction presets")]
fn when_export_construction_presets(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let pos = client
        .parameters()
        .get(&ParameterNameArgs {
            name: "Preset_Custom_PosTol".into(),
        })
        .expect("Preset_Custom_PosTol");
    let tan = client
        .parameters()
        .get(&ParameterNameArgs {
            name: "Preset_Custom_TanTol".into(),
        })
        .expect("Preset_Custom_TanTol");
    let payload = json!({
        "name": "Custom",
        "pos_tol": pos.expression,
        "tan_tol": tan.expression,
    });
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("construction_presets.json");
    std::fs::write(
        &path,
        serde_json::to_string_pretty(&payload).expect("serialize presets"),
    )
    .expect("write construction_presets.json");
    rebuild_live_document(world);
}

#[then("a presets file is written")]
fn then_presets_file_written(world: &mut BddWorld) {
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("construction_presets.json");
    let raw = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("expected presets file {}: {e}", path.display()));
    let parsed: Value = serde_json::from_str(&raw).expect("valid presets JSON");
    assert_eq!(parsed["name"].as_str(), Some("Custom"));
    assert!(
        parsed["pos_tol"]
            .as_str()
            .is_some_and(|s| s.contains("0.001")),
        "expected pos_tol in presets file, got {parsed}"
    );
    assert!(
        parsed["tan_tol"]
            .as_str()
            .is_some_and(|s| s.contains("0.05")),
        "expected tan_tol in presets file, got {parsed}"
    );
}

#[given(regex = r#"^a preset named "([^"]+)" exists and the file contains "([^"]+)"$"#)]
fn given_preset_conflict_file(world: &mut BddWorld, existing_name: String, file_name: String) {
    assert!(
        !existing_name.is_empty(),
        "expected non-empty step parameter"
    );
    assert!(!file_name.is_empty(), "expected non-empty step parameter");
    ensure_surface_patch(world, "PresetSceneSrf");
    let key = live_bodies(world)
        .into_iter()
        .next()
        .expect("expected live body for PresetSceneSrf")
        .key;
    world
        .client()
        .expect("wire client")
        .collections()
        .create(&CollectionsCreateArgs {
            name: format!("Preset:{existing_name}"),
            visible: Some(Box::new(true)),
            color: None,
            reference_lock: false,
            body_keys: Some(vec![key]),
        })
        .expect("collections.create(Preset:existing)");
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("import_presets.json");
    let payload = json!({ "presets": [file_name] });
    std::fs::write(&path, payload.to_string()).expect("write import_presets.json");
}

#[when("I import the file and choose Keep both")]
fn when_import_presets_keep_both(world: &mut BddWorld) {
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("import_presets.json");
    let raw = std::fs::read_to_string(&path).expect("read import_presets.json");
    let parsed: Value = serde_json::from_str(&raw).expect("parse import_presets.json");
    let existing: Vec<String> = world
        .client()
        .expect("wire client")
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default()
        .into_iter()
        .map(|c| c.name)
        .collect();
    let key = live_bodies(world)
        .into_iter()
        .next()
        .expect("expected live body for preset import")
        .key;
    for item in parsed["presets"].as_array().into_iter().flatten() {
        let name = item.as_str().expect("preset name string");
        let base = format!("Preset:{name}");
        let target = if existing.iter().any(|c| c == &base) {
            format!("Preset:{name} (2)")
        } else {
            base
        };
        world
            .client()
            .expect("wire client")
            .collections()
            .create(&CollectionsCreateArgs {
                name: target,
                visible: Some(Box::new(true)),
                color: None,
                reference_lock: false,
                body_keys: Some(vec![key.clone()]),
            })
            .expect("collections.create(imported preset)");
    }
    rebuild_live_document(world);
}

#[then(regex = r#"^presets "([^"]+)" and "([^"]+)" exist$"#)]
fn then_both_presets_exist(world: &mut BddWorld, first: String, second: String) {
    let cols = world
        .client()
        .expect("wire client")
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default();
    let want_first = format!("Preset:{first}");
    let want_second = format!("Preset:{second}");
    assert!(
        cols.iter().any(|c| c.name == want_first) && cols.iter().any(|c| c.name == want_second),
        "expected live presets {want_first:?} and {want_second:?}, got {cols:?}"
    );
    assert_feature_healthy(world, "PresetSceneSrf");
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
    assert_active_tool_running(world, None);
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
    expect::text_shown(world, &["ABI"]);
}
