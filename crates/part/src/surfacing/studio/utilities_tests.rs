// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn incompatible_addon_is_greyed_and_disabled() {
    let mut util = StudioUtilitiesState::default();
    util.addons.push(StudioAddonEntry {
        name: "Legacy".into(),
        max_host_version: util.host_version - 1,
        enabled: true,
        greyed: false,
        actions: vec!["Remove".into()],
    });
    util.open_app_manager();
    assert!(util.addons[0].greyed);
    assert!(!util.addons[0].enabled);
}

#[test]
fn import_presets_keep_both_disambiguates_name() {
    let mut util = StudioUtilitiesState::default();
    util.presets.insert("ClassA".into(), (0.002, 0.05));
    let json = r#"{"ClassA":[0.001,0.02]}"#;
    util.import_presets_keep_both(json).unwrap();
    assert!(util.presets.contains_key("ClassA"));
    assert!(util.presets.contains_key("ClassA (2)"));
}

#[test]
fn abi_mismatch_plugin_stays_unloaded() {
    let mut util = StudioUtilitiesState::default();
    util.plugins.push(StudioPluginEntry {
        name: "Old".into(),
        abi_version: util.host_abi_version - 1,
        loaded: false,
        tools: vec!["OldTool".into()],
        info: String::new(),
    });
    util.load_plugins();
    assert!(!util.plugins[0].loaded);
    assert!(util.plugins[0].info.contains("ABI mismatch"));
}
