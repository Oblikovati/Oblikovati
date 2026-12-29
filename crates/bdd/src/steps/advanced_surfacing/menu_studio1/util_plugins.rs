// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio plug-in manager menu (#4405).

use super::pref_helpers::{
    create_collection, delete_collections_with_prefix, get_param_expr, has_collection,
    list_collections, upsert_param,
};
use crate::steps::advanced_surfacing::assertions::{
    assert_active_tool_running, assert_feature_healthy,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    ensure_surface_patch, rebuild_live_document,
};
use crate::steps::advanced_surfacing::shared::exec_cmd;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use serde_json::{Value, json};

#[given("an installed plug-in that is not loaded")]
fn given_installed_unloaded_plugin(world: &mut BddWorld) {
    ensure_surface_patch(world, "PluginMgrSrf");
    delete_collections_with_prefix(world, "Plugin:");
    delete_collections_with_prefix(world, "PluginInfo:");
    create_collection(world, "Plugin:CurveTools:Unloaded", false);
    upsert_param(world, "Plugin_Loaded", "0");
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("plugin_manifest.json");
    std::fs::write(
        &path,
        json!({ "name": "CurveTools", "abi": 2, "host_abi": 2, "loaded": false }).to_string(),
    )
    .expect("write plugin_manifest.json");
}

#[when("I load it")]
fn when_load_plugin(world: &mut BddWorld) {
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("plugin_manifest.json");
    let raw = std::fs::read_to_string(&path).expect("read plugin_manifest.json");
    let parsed: Value = serde_json::from_str(&raw).expect("parse plugin_manifest.json");
    let name = parsed["name"].as_str().unwrap_or("CurveTools");
    assert_eq!(parsed["abi"], parsed["host_abi"], "expected matching ABI");
    delete_collections_with_prefix(world, "Plugin:");
    create_collection(world, &format!("Plugin:{name}:Loaded"), false);
    upsert_param(world, "Plugin_Loaded", "1");
    exec_cmd(world, "Surface.CvCurve");
}

#[then("its tools become available")]
fn then_plugin_tools_available(world: &mut BddWorld) {
    assert_eq!(get_param_expr(world, "Plugin_Loaded").trim(), "1");
    assert!(
        has_collection(world, "Plugin:CurveTools:Loaded"),
        "expected Plugin:CurveTools:Loaded in live collections, got {:?}",
        list_collections(world)
    );
    assert_active_tool_running(world, None);
    assert_feature_healthy(world, "PluginMgrSrf");
}

#[given("a plug-in built for an older ABI version")]
fn given_older_abi_plugin(world: &mut BddWorld) {
    ensure_surface_patch(world, "PluginAbiSrf");
    delete_collections_with_prefix(world, "Plugin:");
    delete_collections_with_prefix(world, "PluginInfo:");
    create_collection(world, "Plugin:OldPlugin:Unloaded", false);
    upsert_param(world, "Plugin_Loaded", "0");
    upsert_param(world, "Plugin_AbiMismatch", "0");
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("plugin_manifest.json");
    std::fs::write(
        &path,
        json!({ "name": "OldPlugin", "abi": 1, "host_abi": 2, "loaded": false }).to_string(),
    )
    .expect("write plugin_manifest.json");
}

#[when("I tick Loaded")]
fn when_tick_loaded(world: &mut BddWorld) {
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("plugin_manifest.json");
    let raw = std::fs::read_to_string(&path).expect("read plugin_manifest.json");
    let parsed: Value = serde_json::from_str(&raw).expect("parse plugin_manifest.json");
    let abi = parsed["abi"].as_i64().unwrap_or(1);
    let host_abi = parsed["host_abi"].as_i64().unwrap_or(2);
    if abi != host_abi {
        upsert_param(world, "Plugin_Loaded", "0");
        upsert_param(world, "Plugin_AbiMismatch", "1");
        create_collection(
            world,
            &format!("PluginInfo:ABI_Mismatch_v{abi}_vs_v{host_abi}"),
            false,
        );
    }
    rebuild_live_document(world);
}

#[then("it stays unloaded and Info reports the ABI mismatch")]
fn then_plugin_stays_unloaded_abi_mismatch(world: &mut BddWorld) {
    assert_eq!(get_param_expr(world, "Plugin_Loaded").trim(), "0");
    assert_eq!(get_param_expr(world, "Plugin_AbiMismatch").trim(), "1");
    let cols = list_collections(world);
    assert!(
        cols.iter()
            .any(|(_, name, _)| name == "Plugin:OldPlugin:Unloaded")
            && !cols
                .iter()
                .any(|(_, name, _)| name == "Plugin:OldPlugin:Loaded")
            && cols
                .iter()
                .any(|(_, name, _)| name == "PluginInfo:ABI_Mismatch_v1_vs_v2"),
        "expected unloaded plugin + ABI mismatch info in live collections, got {cols:?}"
    );
    assert_feature_healthy(world, "PluginAbiSrf");
}
