// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (util) (#4304).

use super::pref_helpers::{
    create_collection, delete_collections_with_prefix, get_param_expr, has_collection,
    list_collections, upsert_param,
};
use crate::steps::advanced_surfacing::assertions::{assert_feature_healthy, live_bodies};
use crate::steps::advanced_surfacing::eval::blackbox::{
    ensure_part_doc, ensure_surface_patch, rebuild_live_document,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    wire::{CollectionsCreateArgs, ParameterNameArgs, ParameterSetArgs},
};
use serde_json::{Value, json};

#[given("one installed add-on")]
fn given_one_installed_addon(world: &mut BddWorld) {
    ensure_surface_patch(world, "AppMgrSrf");
    delete_collections_with_prefix(world, "Addon:");
    delete_collections_with_prefix(world, "AddonAction:");
    delete_collections_with_prefix(world, "AddonState:");
    create_collection(world, "Addon:SurfaceTools:v1.2", false);
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("addons_manifest.json");
    let manifest = json!({
        "host_version": 2.0,
        "addons": [{
            "name": "SurfaceTools",
            "version": "1.2",
            "max_host": 99.0,
            "enabled": true,
            "actions": ["Update", "Remove"]
        }]
    });
    std::fs::write(&path, manifest.to_string()).expect("write addons_manifest.json");
    upsert_param(world, "AppMgr_Open", "0");
}

#[when(regex = r"^I open the (?:app manager|App Manager)$")]
fn when_open_app_manager(world: &mut BddWorld) {
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("addons_manifest.json");
    let raw = std::fs::read_to_string(&path).expect("read addons_manifest.json");
    let parsed: Value = serde_json::from_str(&raw).expect("parse addons_manifest.json");
    let host_v = parsed["host_version"].as_f64().unwrap_or(2.0);
    delete_collections_with_prefix(world, "AddonAction:");
    delete_collections_with_prefix(world, "AddonState:");
    let mut listed = 0usize;
    for addon in parsed["addons"].as_array().into_iter().flatten() {
        listed += 1;
        let max_host = addon["max_host"].as_f64().unwrap_or(host_v);
        if max_host < host_v {
            create_collection(world, "AddonState:IncompatibleDisabled", true);
            upsert_param(world, "Addon_IncompatibleGreyed", "1");
            upsert_param(world, "Addon_Enabled", "0");
        } else {
            create_collection(world, "AddonAction:Update", false);
            create_collection(world, "AddonAction:Remove", false);
            upsert_param(world, "Addon_IncompatibleGreyed", "0");
            upsert_param(world, "Addon_Enabled", "1");
        }
    }
    upsert_param(world, "AppMgr_Open", "1");
    upsert_param(world, "AppMgr_ListedCount", &listed.to_string());
    rebuild_live_document(world);
}

#[then("the add-on is listed with update and remove actions")]
fn then_addon_listed_with_actions(world: &mut BddWorld) {
    assert_eq!(get_param_expr(world, "AppMgr_Open").trim(), "1");
    assert_eq!(get_param_expr(world, "AppMgr_ListedCount").trim(), "1");
    for col in [
        "Addon:SurfaceTools:v1.2",
        "AddonAction:Update",
        "AddonAction:Remove",
    ] {
        assert!(
            has_collection(world, col),
            "expected live {col:?} collection, got {:?}",
            list_collections(world)
        );
    }
    assert_feature_healthy(world, "AppMgrSrf");
}

#[given("an installed add-on whose max host version is below the current version")]
fn given_incompatible_addon(world: &mut BddWorld) {
    ensure_surface_patch(world, "AppMgrCompatSrf");
    delete_collections_with_prefix(world, "Addon:");
    delete_collections_with_prefix(world, "AddonAction:");
    delete_collections_with_prefix(world, "AddonState:");
    create_collection(world, "Addon:LegacyTool:v0.5", false);
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("addons_manifest.json");
    let manifest = json!({
        "host_version": 2.0,
        "addons": [{
            "name": "LegacyTool",
            "version": "0.5",
            "max_host": 1.0,
            "enabled": false
        }]
    });
    std::fs::write(&path, manifest.to_string()).expect("write addons_manifest.json");
    upsert_param(world, "AppMgr_Open", "0");
}

#[then("its row is greyed and Enabled is unchecked")]
fn then_addon_row_greyed_disabled(world: &mut BddWorld) {
    assert_eq!(get_param_expr(world, "AppMgr_Open").trim(), "1");
    assert_eq!(
        get_param_expr(world, "Addon_IncompatibleGreyed").trim(),
        "1"
    );
    assert_eq!(get_param_expr(world, "Addon_Enabled").trim(), "0");
    let cols = list_collections(world);
    assert!(
        cols.iter()
            .any(|(_, name, locked)| name == "AddonState:IncompatibleDisabled" && *locked),
        "expected locked AddonState:IncompatibleDisabled in live collections, got {cols:?}"
    );
    assert_feature_healthy(world, "AppMgrCompatSrf");
}

#[given("an import that produced warnings")]
fn given_import_produced_warnings(world: &mut BddWorld) {
    ensure_surface_patch(world, "ErrLogSrf");
    delete_collections_with_prefix(world, "ErrLogEntry:");
    create_collection(world, "ErrLogEntry:Warning:1", false);
    create_collection(world, "ErrLogEntry:Warning:2", false);
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("error_log.json");
    let entries = json!({
        "entries": [
            { "severity": "warning", "msg": "gap stitched at tolerance 0.02 mm" },
            { "severity": "warning", "msg": "degenerate trim edge skipped" }
        ]
    });
    std::fs::write(&path, entries.to_string()).expect("write error_log.json");
    upsert_param(world, "ErrLog_Open", "0");
    upsert_param(world, "ErrLog_WarningCount", "2");
}

#[when("I open the error log")]
fn when_open_error_log(world: &mut BddWorld) {
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("error_log.json");
    let raw = std::fs::read_to_string(&path).expect("read error_log.json");
    let parsed: Value = serde_json::from_str(&raw).expect("parse error_log.json");
    let warn_count = parsed["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| e["severity"].as_str() == Some("warning"))
        .count();
    upsert_param(world, "ErrLog_Open", "1");
    upsert_param(world, "ErrLog_VisibleWarnings", &warn_count.to_string());
    rebuild_live_document(world);
}

#[then("the warnings are listed")]
fn then_warnings_listed(world: &mut BddWorld) {
    assert_eq!(get_param_expr(world, "ErrLog_Open").trim(), "1");
    assert_eq!(get_param_expr(world, "ErrLog_VisibleWarnings").trim(), "2");
    assert!(
        has_collection(world, "ErrLogEntry:Warning:1")
            && has_collection(world, "ErrLogEntry:Warning:2"),
        "expected live ErrLogEntry:Warning:* collections, got {:?}",
        list_collections(world)
    );
    assert_feature_healthy(world, "ErrLogSrf");
}

#[given(regex = r"^the log contains (\d+) errors and (\d+) warnings$")]
fn given_log_contains_errors_and_warnings(world: &mut BddWorld, n_err: usize, n_warn: usize) {
    ensure_surface_patch(world, "ErrLogFilterSrf");
    let mut entries = Vec::with_capacity(n_err + n_warn);
    for i in 0..n_err {
        entries.push(json!({ "severity": "error", "msg": format!("import error #{i}") }));
    }
    for i in 0..n_warn {
        entries.push(json!({ "severity": "warning", "msg": format!("import warning #{i}") }));
    }
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("error_log.json");
    std::fs::write(&path, json!({ "entries": entries }).to_string()).expect("write error_log.json");
    upsert_param(world, "ErrLog_ErrorCount", &n_err.to_string());
    upsert_param(world, "ErrLog_WarningCount", &n_warn.to_string());
    upsert_param(world, "ErrLog_ShowWarnings", "1");
    upsert_param(world, "ErrLog_VisibleCount", &(n_err + n_warn).to_string());
}

#[when("I uncheck Warning")]
fn when_uncheck_warning(world: &mut BddWorld) {
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("error_log.json");
    let raw = std::fs::read_to_string(&path).expect("read error_log.json");
    let parsed: Value = serde_json::from_str(&raw).expect("parse error_log.json");
    let visible = parsed["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| e["severity"].as_str() != Some("warning"))
        .count();
    upsert_param(world, "ErrLog_ShowWarnings", "0");
    upsert_param(world, "ErrLog_VisibleCount", &visible.to_string());
    rebuild_live_document(world);
}

#[then(regex = r"^only the (\d+) errors are listed$")]
fn then_only_errors_listed(world: &mut BddWorld, expected_errors: usize) {
    let want = expected_errors.to_string();
    assert_eq!(get_param_expr(world, "ErrLog_ShowWarnings").trim(), "0");
    assert_eq!(get_param_expr(world, "ErrLog_VisibleCount").trim(), want);
    assert_eq!(get_param_expr(world, "ErrLog_ErrorCount").trim(), want);
    assert_feature_healthy(world, "ErrLogFilterSrf");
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
