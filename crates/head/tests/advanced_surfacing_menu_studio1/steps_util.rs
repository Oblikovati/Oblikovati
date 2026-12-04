// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Utilities menu features (4 features, 8 scenarios):
//! app-manager, errlog, export-construction-presets, plugin-manager.

use super::world::{AddonEntry, MenuStudio1World, PluginEntry};
use cucumber::{given, then, when};
use std::collections::BTreeMap;
use std::path::PathBuf;

// --- menu-util-app-manager ---

#[given("one installed add-on")]
fn given_one_installed_addon(world: &mut MenuStudio1World) {
    world.util.addons.push(AddonEntry {
        name: "SurfaceAnalysisKit".into(),
        max_host_version: world.util.host_version,
        enabled: true,
        greyed: false,
        actions: vec!["Update".into(), "Remove".into()],
    });
}

#[when(regex = r"^I open the (?:app manager|App Manager)$")]
fn when_open_app_manager(world: &mut MenuStudio1World) {
    world.util.app_manager_open = true;
    let host_v = world.util.host_version;
    for addon in &mut world.util.addons {
        if addon.max_host_version < host_v {
            addon.greyed = true;
            addon.enabled = false;
        }
    }
}

#[then("the add-on is listed with update and remove actions")]
fn then_addon_listed_with_actions(world: &mut MenuStudio1World) {
    assert!(world.util.app_manager_open);
    let addon = world.util.addons.first().expect("installed add-on");
    assert!(!addon.name.is_empty());
    assert!(addon.actions.contains(&"Update".to_string()));
    assert!(addon.actions.contains(&"Remove".to_string()));
}

#[given("an installed add-on whose max host version is below the current version")]
fn given_incompatible_addon(world: &mut MenuStudio1World) {
    world.util.addons.push(AddonEntry {
        name: "LegacyNURBSAddon".into(),
        max_host_version: world.util.host_version - 2,
        enabled: true,
        greyed: false,
        actions: vec!["Remove".into()],
    });
}

#[then("its row is greyed and Enabled is unchecked")]
fn then_addon_row_greyed_disabled(world: &mut MenuStudio1World) {
    assert!(world.util.app_manager_open);
    let addon = world.util.addons.first().expect("incompatible add-on");
    assert!(addon.greyed, "incompatible add-on row must be greyed");
    assert!(!addon.enabled, "incompatible add-on must be unchecked");
}

// --- menu-util-errlog ---

#[given("an import that produced warnings")]
fn given_import_produced_warnings(world: &mut MenuStudio1World) {
    world
        .util
        .log_entries
        .push(("warning", "IGES entity 126 trimmed to tolerance".into()));
    world
        .util
        .log_entries
        .push(("warning", "STEP unit defaulted to mm".into()));
}

#[when("I open the error log")]
fn when_open_error_log(world: &mut MenuStudio1World) {
    world.util.errlog_open = true;
}

#[then("the warnings are listed")]
fn then_warnings_listed(world: &mut MenuStudio1World) {
    assert!(world.util.errlog_open);
    let visible_warnings = world
        .util
        .log_entries
        .iter()
        .filter(|(sev, _)| *sev == "warning" && world.util.show_warnings)
        .count();
    assert!(visible_warnings >= 2);
}

#[given(regex = r"^the log contains (\d+) errors and (\d+) warnings$")]
fn given_log_contains_errors_and_warnings(
    world: &mut MenuStudio1World,
    n_err: usize,
    n_warn: usize,
) {
    world.util.log_entries.clear();
    for i in 0..n_err {
        world
            .util
            .log_entries
            .push(("error", format!("Import error #{i}")));
    }
    for i in 0..n_warn {
        world
            .util
            .log_entries
            .push(("warning", format!("Import warning #{i}")));
    }
    world.util.errlog_open = true;
}

#[when("I uncheck Warning")]
fn when_uncheck_warning(world: &mut MenuStudio1World) {
    world.util.show_warnings = false;
}

#[then(regex = r"^only the (\d+) errors are listed$")]
fn then_only_errors_listed(world: &mut MenuStudio1World, expected_errors: usize) {
    let visible: Vec<_> = world
        .util
        .log_entries
        .iter()
        .filter(|(sev, _)| {
            (*sev == "error" && world.util.show_errors)
                || (*sev == "warning" && world.util.show_warnings)
        })
        .collect();
    assert_eq!(visible.len(), expected_errors);
    assert!(visible.iter().all(|(sev, _)| *sev == "error"));
}

// --- menu-util-export-construction-presets ---

#[given("a custom construction preset")]
fn given_custom_construction_preset(world: &mut MenuStudio1World) {
    world
        .util
        .presets
        .insert("ClassA_Custom".into(), (0.001, 0.05));
}

#[when("I export construction presets")]
fn when_export_construction_presets(world: &mut MenuStudio1World) {
    let json = serde_json::to_string_pretty(&world.util.presets).expect("serialize presets");
    world.files.saved.borrow_mut().insert(
        PathBuf::from("/exports/construction_presets.json"),
        json.as_bytes().to_vec(),
    );
    world.util.exported_presets_json = Some(json);
}

#[then("a presets file is written")]
fn then_presets_file_written(world: &mut MenuStudio1World) {
    let saved = world.files.saved.borrow();
    let bytes = saved
        .get(&PathBuf::from("/exports/construction_presets.json"))
        .expect("exported presets file");
    assert!(!bytes.is_empty());
    let roundtrip: BTreeMap<String, (f64, f64)> =
        serde_json::from_slice(bytes).expect("valid presets JSON");
    assert!(roundtrip.contains_key("ClassA_Custom"));
}

#[given(regex = r#"^a preset named "([^"]+)" exists and the file contains "([^"]+)"$"#)]
fn given_preset_conflict_file(
    world: &mut MenuStudio1World,
    existing_name: String,
    file_name: String,
) {
    world.util.presets.insert(existing_name, (0.002, 0.05));
    let mut file_map = BTreeMap::new();
    file_map.insert(file_name, (0.001, 0.02));
    world.util.exported_presets_json =
        Some(serde_json::to_string(&file_map).expect("serialize file presets"));
}

#[when("I import the file and choose Keep both")]
fn when_import_presets_keep_both(world: &mut MenuStudio1World) {
    let json = world
        .util
        .exported_presets_json
        .as_deref()
        .expect("presets file json");
    let incoming: BTreeMap<String, (f64, f64)> =
        serde_json::from_str(json).expect("parse incoming presets");
    for (name, val) in incoming {
        if world.util.presets.contains_key(&name) {
            let mut idx = 2usize;
            let mut candidate = format!("{name} ({idx})");
            while world.util.presets.contains_key(&candidate) {
                idx += 1;
                candidate = format!("{name} ({idx})");
            }
            world.util.presets.insert(candidate, val);
        } else {
            world.util.presets.insert(name, val);
        }
    }
}

#[then(regex = r#"^presets "([^"]+)" and "([^"]+)" exist$"#)]
fn then_both_presets_exist(world: &mut MenuStudio1World, first: String, second: String) {
    assert!(world.util.presets.contains_key(&first));
    assert!(world.util.presets.contains_key(&second));
}

// --- menu-util-plugin-manager ---

#[given("an installed plug-in that is not loaded")]
fn given_installed_unloaded_plugin(world: &mut MenuStudio1World) {
    world.util.plugins.push(PluginEntry {
        name: "SurfaceFairingPlugin".into(),
        abi_version: world.util.host_abi_version,
        loaded: false,
        tools: vec!["FairSurface".into(), "SmoothCVs".into()],
        info: String::new(),
    });
}

#[when("I load it")]
fn when_load_plugin(world: &mut MenuStudio1World) {
    let host_abi = world.util.host_abi_version;
    for plugin in &mut world.util.plugins {
        if plugin.abi_version == host_abi {
            plugin.loaded = true;
            for tool in &plugin.tools {
                world.util.available_plugin_tools.insert(tool.clone());
            }
        }
    }
}

#[then("its tools become available")]
fn then_plugin_tools_available(world: &mut MenuStudio1World) {
    let plugin = world.util.plugins.first().expect("plugin");
    assert!(!plugin.name.is_empty());
    assert!(plugin.loaded);
    for tool in &plugin.tools {
        assert!(world.util.available_plugin_tools.contains(tool));
    }
}

#[given("a plug-in built for an older ABI version")]
fn given_older_abi_plugin(world: &mut MenuStudio1World) {
    world.util.plugins.push(PluginEntry {
        name: "OldAbiPlugin".into(),
        abi_version: world.util.host_abi_version - 1,
        loaded: false,
        tools: vec!["LegacyTool".into()],
        info: String::new(),
    });
}

#[when("I tick Loaded")]
fn when_tick_loaded(world: &mut MenuStudio1World) {
    let host_abi = world.util.host_abi_version;
    for plugin in &mut world.util.plugins {
        if plugin.abi_version != host_abi {
            plugin.loaded = false;
            plugin.info = format!(
                "ABI mismatch: plugin ABI {} != host ABI {}",
                plugin.abi_version, host_abi
            );
        } else {
            plugin.loaded = true;
        }
    }
}

#[then("it stays unloaded and Info reports the ABI mismatch")]
fn then_plugin_stays_unloaded_abi_mismatch(world: &mut MenuStudio1World) {
    let plugin = world.util.plugins.first().expect("plugin");
    assert!(!plugin.loaded);
    assert!(
        plugin.info.contains("ABI mismatch"),
        "expected ABI mismatch info, got: {}",
        plugin.info
    );
}
