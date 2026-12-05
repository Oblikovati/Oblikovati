// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Utilities menu features (4 features, 8 scenarios):
//! app-manager, errlog, export-construction-presets, plugin-manager.

use super::world::MenuStudio1World;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::studio::{
    StudioAddonEntry, StudioLogSeverity, StudioPluginEntry,
};
use std::collections::BTreeMap;
use std::path::PathBuf;

// --- menu-util-app-manager ---

#[given("one installed add-on")]
fn given_one_installed_addon(world: &mut MenuStudio1World) {
    let util = &mut world.owner.studio_workspace_mut().utilities;
    let host_v = util.host_version;
    util.addons.push(StudioAddonEntry {
        name: "SurfaceAnalysisKit".into(),
        max_host_version: host_v,
        enabled: true,
        greyed: false,
        actions: vec!["Update".into(), "Remove".into()],
    });
}

#[when(regex = r"^I open the (?:app manager|App Manager)$")]
fn when_open_app_manager(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .utilities
        .open_app_manager();
}

#[then("the add-on is listed with update and remove actions")]
fn then_addon_listed_with_actions(world: &mut MenuStudio1World) {
    let util = &world.owner.studio_workspace().utilities;
    assert!(util.app_manager_open);
    let addon = util.addons.first().expect("installed add-on");
    assert!(!addon.name.is_empty());
    assert!(addon.actions.contains(&"Update".to_string()));
    assert!(addon.actions.contains(&"Remove".to_string()));
}

#[given("an installed add-on whose max host version is below the current version")]
fn given_incompatible_addon(world: &mut MenuStudio1World) {
    let util = &mut world.owner.studio_workspace_mut().utilities;
    let old_v = util.host_version - 2;
    util.addons.push(StudioAddonEntry {
        name: "LegacyNURBSAddon".into(),
        max_host_version: old_v,
        enabled: true,
        greyed: false,
        actions: vec!["Remove".into()],
    });
}

#[then("its row is greyed and Enabled is unchecked")]
fn then_addon_row_greyed_disabled(world: &mut MenuStudio1World) {
    let util = &world.owner.studio_workspace().utilities;
    assert!(util.app_manager_open);
    let addon = util.addons.first().expect("incompatible add-on");
    assert!(addon.greyed, "incompatible add-on row must be greyed");
    assert!(!addon.enabled, "incompatible add-on must be unchecked");
}

// --- menu-util-errlog ---

#[given("an import that produced warnings")]
fn given_import_produced_warnings(world: &mut MenuStudio1World) {
    let util = &mut world.owner.studio_workspace_mut().utilities;
    util.log_entries.push((
        StudioLogSeverity::Warning,
        "IGES entity 126 trimmed to tolerance".into(),
    ));
    util.log_entries.push((
        StudioLogSeverity::Warning,
        "STEP unit defaulted to mm".into(),
    ));
}

#[when("I open the error log")]
fn when_open_error_log(world: &mut MenuStudio1World) {
    world.owner.studio_workspace_mut().utilities.errlog_open = true;
}

#[then("the warnings are listed")]
fn then_warnings_listed(world: &mut MenuStudio1World) {
    let util = &world.owner.studio_workspace().utilities;
    assert!(util.errlog_open);
    let visible_warnings = util
        .visible_log_entries()
        .into_iter()
        .filter(|(sev, _)| *sev == StudioLogSeverity::Warning)
        .count();
    assert!(visible_warnings >= 2);
}

#[given(regex = r"^the log contains (\d+) errors and (\d+) warnings$")]
fn given_log_contains_errors_and_warnings(
    world: &mut MenuStudio1World,
    n_err: usize,
    n_warn: usize,
) {
    let util = &mut world.owner.studio_workspace_mut().utilities;
    util.log_entries.clear();
    for i in 0..n_err {
        util.log_entries
            .push((StudioLogSeverity::Error, format!("Import error #{i}")));
    }
    for i in 0..n_warn {
        util.log_entries
            .push((StudioLogSeverity::Warning, format!("Import warning #{i}")));
    }
    util.errlog_open = true;
}

#[when("I uncheck Warning")]
fn when_uncheck_warning(world: &mut MenuStudio1World) {
    world.owner.studio_workspace_mut().utilities.show_warnings = false;
}

#[then(regex = r"^only the (\d+) errors are listed$")]
fn then_only_errors_listed(world: &mut MenuStudio1World, expected_errors: usize) {
    let visible = world
        .owner
        .studio_workspace()
        .utilities
        .visible_log_entries();
    assert_eq!(visible.len(), expected_errors);
    assert!(
        visible
            .iter()
            .all(|(sev, _)| *sev == StudioLogSeverity::Error)
    );
}

// --- menu-util-export-construction-presets ---

#[given("a custom construction preset")]
fn given_custom_construction_preset(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .utilities
        .presets
        .insert("ClassA_Custom".into(), (0.001, 0.05));
}

#[when("I export construction presets")]
fn when_export_construction_presets(world: &mut MenuStudio1World) {
    let json = world
        .owner
        .studio_workspace_mut()
        .utilities
        .export_presets_json()
        .expect("serialize presets");
    world.files.saved.borrow_mut().insert(
        PathBuf::from("/exports/construction_presets.json"),
        json.as_bytes().to_vec(),
    );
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
    let util = &mut world.owner.studio_workspace_mut().utilities;
    util.presets.insert(existing_name, (0.002, 0.05));
    let mut file_map = BTreeMap::new();
    file_map.insert(file_name, (0.001, 0.02));
    util.exported_presets_json =
        Some(serde_json::to_string(&file_map).expect("serialize file presets"));
}

#[when("I import the file and choose Keep both")]
fn when_import_presets_keep_both(world: &mut MenuStudio1World) {
    let util = &mut world.owner.studio_workspace_mut().utilities;
    let json = util
        .exported_presets_json
        .clone()
        .expect("presets file json");
    util.import_presets_keep_both(&json)
        .expect("import presets keeping both");
}

#[then(regex = r#"^presets "([^"]+)" and "([^"]+)" exist$"#)]
fn then_both_presets_exist(world: &mut MenuStudio1World, first: String, second: String) {
    let util = &world.owner.studio_workspace().utilities;
    assert!(util.presets.contains_key(&first));
    assert!(util.presets.contains_key(&second));
}

// --- menu-util-plugin-manager ---

#[given("an installed plug-in that is not loaded")]
fn given_installed_unloaded_plugin(world: &mut MenuStudio1World) {
    let util = &mut world.owner.studio_workspace_mut().utilities;
    let host_abi = util.host_abi_version;
    util.plugins.push(StudioPluginEntry {
        name: "SurfaceFairingPlugin".into(),
        abi_version: host_abi,
        loaded: false,
        tools: vec!["FairSurface".into(), "SmoothCVs".into()],
        info: String::new(),
    });
}

#[when("I load it")]
fn when_load_plugin(world: &mut MenuStudio1World) {
    world.owner.studio_workspace_mut().utilities.load_plugins();
}

#[then("its tools become available")]
fn then_plugin_tools_available(world: &mut MenuStudio1World) {
    let util = &world.owner.studio_workspace().utilities;
    let plugin = util.plugins.first().expect("plugin");
    assert!(!plugin.name.is_empty());
    assert!(plugin.loaded);
    for tool in &plugin.tools {
        assert!(util.available_plugin_tools.contains(tool));
    }
}

#[given("a plug-in built for an older ABI version")]
fn given_older_abi_plugin(world: &mut MenuStudio1World) {
    let util = &mut world.owner.studio_workspace_mut().utilities;
    let old_abi = util.host_abi_version - 1;
    util.plugins.push(StudioPluginEntry {
        name: "OldAbiPlugin".into(),
        abi_version: old_abi,
        loaded: false,
        tools: vec!["LegacyTool".into()],
        info: String::new(),
    });
}

#[when("I tick Loaded")]
fn when_tick_loaded(world: &mut MenuStudio1World) {
    world.owner.studio_workspace_mut().utilities.load_plugins();
}

#[then("it stays unloaded and Info reports the ABI mismatch")]
fn then_plugin_stays_unloaded_abi_mismatch(world: &mut MenuStudio1World) {
    let plugin = world
        .owner
        .studio_workspace()
        .utilities
        .plugins
        .first()
        .expect("plugin");
    assert!(!plugin.loaded);
    assert!(
        plugin.info.contains("ABI mismatch"),
        "expected ABI mismatch info, got: {}",
        plugin.info
    );
}
