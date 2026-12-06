// SPDX-License-Identifier: GPL-2.0-only
//! Studio utilities: App Manager, Error Log, Construction Presets import/export,
//! Plugin Manager, System Diagnostics GPU reporting, and Tool Resets (Milestone M49; Refs #4260, #4261).

use std::collections::{BTreeMap, BTreeSet};

/// Installed add-on descriptor managed by the Studio App Manager.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudioAddonEntry {
    pub name: String,
    pub max_host_version: u32,
    pub enabled: bool,
    pub greyed: bool,
    pub actions: Vec<String>,
}

/// Installed plug-in descriptor managed by the Studio Plug-in Manager.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudioPluginEntry {
    pub name: String,
    pub abi_version: u32,
    pub loaded: bool,
    pub tools: Vec<String>,
    pub info: String,
}

/// Severity classification for Studio Error Log entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StudioLogSeverity {
    Error,
    Warning,
}

/// GPU adapter descriptor surfaced by System Diagnostics.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudioGpuAdapterInfo {
    pub name: String,
    pub driver: String,
    pub active: bool,
}

/// Studio Utilities state owned by the desktop shell.
#[derive(Clone, Debug)]
pub struct StudioUtilitiesState {
    pub host_version: u32,
    pub host_abi_version: u32,
    pub addons: Vec<StudioAddonEntry>,
    pub app_manager_open: bool,
    pub log_entries: Vec<(StudioLogSeverity, String)>,
    pub errlog_open: bool,
    pub show_errors: bool,
    pub show_warnings: bool,
    pub presets: BTreeMap<String, (f64, f64)>,
    pub exported_presets_json: Option<String>,
    pub plugins: Vec<StudioPluginEntry>,
    pub available_plugin_tools: BTreeSet<String>,
    pub gpu_adapters: Vec<StudioGpuAdapterInfo>,
    pub diagnostics_report: Vec<String>,
    pub tool_options: BTreeMap<String, BTreeMap<String, f64>>,
    pub tool_defaults: BTreeMap<String, BTreeMap<String, f64>>,
    pub confirmation_dialog: Option<String>,
}

impl Default for StudioUtilitiesState {
    fn default() -> Self {
        Self {
            host_version: 2026,
            host_abi_version: 4,
            addons: Vec::new(),
            app_manager_open: false,
            log_entries: Vec::new(),
            errlog_open: false,
            show_errors: true,
            show_warnings: true,
            presets: BTreeMap::new(),
            exported_presets_json: None,
            plugins: Vec::new(),
            available_plugin_tools: BTreeSet::new(),
            gpu_adapters: vec![StudioGpuAdapterInfo {
                name: "llvmpipe (LLVM)".to_string(),
                driver: "Mesa Lavapipe Vulkan 1.3".to_string(),
                active: true,
            }],
            diagnostics_report: Vec::new(),
            tool_options: BTreeMap::new(),
            tool_defaults: BTreeMap::new(),
            confirmation_dialog: None,
        }
    }
}

impl StudioUtilitiesState {
    /// Open the App Manager and evaluate add-on host version compatibility.
    pub fn open_app_manager(&mut self) {
        self.app_manager_open = true;
        let host_v = self.host_version;
        for addon in &mut self.addons {
            if addon.max_host_version < host_v {
                addon.greyed = true;
                addon.enabled = false;
            }
        }
    }

    /// Return currently visible Error Log entries honoring `show_errors` and `show_warnings`.
    pub fn visible_log_entries(&self) -> Vec<(StudioLogSeverity, &str)> {
        self.log_entries
            .iter()
            .filter(|(sev, _)| match sev {
                StudioLogSeverity::Error => self.show_errors,
                StudioLogSeverity::Warning => self.show_warnings,
            })
            .map(|(sev, msg)| (*sev, msg.as_str()))
            .collect()
    }

    /// Serialize `presets` to pretty JSON and cache it in `exported_presets_json`.
    pub fn export_presets_json(&mut self) -> Result<String, String> {
        let json = serde_json::to_string_pretty(&self.presets).map_err(|e| e.to_string())?;
        self.exported_presets_json = Some(json.clone());
        Ok(json)
    }

    /// Import presets from JSON, keeping both existing and incoming entries on name conflict.
    pub fn import_presets_keep_both(&mut self, json: &str) -> Result<(), String> {
        let incoming: BTreeMap<String, (f64, f64)> =
            serde_json::from_str(json).map_err(|e| e.to_string())?;
        for (name, val) in incoming {
            if self.presets.contains_key(&name) {
                let mut idx = 2usize;
                let mut candidate = format!("{name} ({idx})");
                while self.presets.contains_key(&candidate) {
                    idx += 1;
                    candidate = format!("{name} ({idx})");
                }
                self.presets.insert(candidate, val);
            } else {
                self.presets.insert(name, val);
            }
        }
        Ok(())
    }

    /// Attempt to load all registered plug-ins, rejecting ABI mismatches with a diagnostic message.
    pub fn load_plugins(&mut self) {
        let host_abi = self.host_abi_version;
        for plugin in &mut self.plugins {
            if plugin.abi_version == host_abi {
                plugin.loaded = true;
                plugin.info.clear();
                for tool in &plugin.tools {
                    self.available_plugin_tools.insert(tool.clone());
                }
            } else {
                plugin.loaded = false;
                plugin.info = format!(
                    "ABI mismatch: plugin ABI {} != host ABI {}",
                    plugin.abi_version, host_abi
                );
            }
        }
    }

    /// Build the System Diagnostics GPU & driver report.
    pub fn open_system_diagnostics(&mut self) -> &[String] {
        self.diagnostics_report = self
            .gpu_adapters
            .iter()
            .map(|gpu| {
                let tag = if gpu.active { " (active)" } else { "" };
                format!("{} | Driver: {}{}", gpu.name, gpu.driver, tag)
            })
            .collect();
        &self.diagnostics_report
    }

    /// Reset all tool options back to their registered defaults.
    pub fn reset_all_tool_options(&mut self) {
        self.tool_options = self.tool_defaults.clone();
    }

    /// Request a Factory Reset, presenting a confirmation dialog before resetting anything.
    pub fn request_factory_reset(&mut self) {
        self.confirmation_dialog =
            Some("Confirm Factory Reset: reset all tools and preferences to defaults?".into());
    }
}

#[cfg(test)]
mod tests {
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
}
