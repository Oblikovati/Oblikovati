// SPDX-License-Identifier: GPL-2.0-only
//! The named settings of the feature panels, in the profile of the user (#4401, #4424).

use super::{DesktopRuntime, prompt_preferences};
use oblikovati_command_core::{PropertyPanelSpec, ToolLaunchMode};
use oblikovati_gui::declarative::panel_presets::{
    PanelPresets, PanelSettings, PresetAction, PresetValue, panel_settings,
};
use oblikovati_workspace::DocumentFiles;
use std::path::Path;

/// The key in `options.yaml`.
const SECTION: &str = "panel_presets";

pub(super) fn load(options: &Path) -> Result<PanelPresets, String> {
    let stored = prompt_preferences::load_section(options, SECTION)?;
    Ok(stored.unwrap_or_default())
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The open panel when it makes a feature, and whether the feature is new.
    fn preset_panel(&self) -> Option<(PropertyPanelSpec, bool)> {
        if !self.workspace.panel_changes_bodies() {
            return None;
        }
        let tool = self.workspace.repl().active_tool()?;
        let is_new = tool.launch_mode() == ToolLaunchMode::Create;
        Some((tool.panel_spec(), is_new))
    }

    /// Show the row of presets in the open panel.
    pub(super) fn show_presets(&mut self) {
        let Some((panel, _)) = self.preset_panel() else {
            return;
        };
        let row = self.frame.panel_presets.row(&panel.command_id);
        self.shell.property_panel_mut().offer_presets(row);
    }

    /// Give a new feature the settings that the user wants for a start. A feature that exists
    /// keeps its own.
    pub(super) fn start_with_presets(&mut self) {
        let Some((panel, is_new)) = self.preset_panel() else {
            return;
        };
        if is_new {
            let settings = self.frame.panel_presets.first_settings(&panel.command_id);
            self.take_settings(settings);
        } else {
            self.frame.panel_presets.show_no_preset(&panel.command_id);
        }
    }

    pub(super) fn apply_preset_action(&mut self, action: &PresetAction) {
        let Some((panel, _)) = self.preset_panel() else {
            return;
        };
        let taken = self.frame.panel_presets.apply(action, &panel);
        let kept = taken.map(|settings| self.take_settings(settings));
        if let Err(cause) = kept.and_then(|()| self.keep_presets()) {
            self.status_message = cause;
        }
    }

    /// The settings of the new feature that OK or Apply makes now.
    pub(super) fn new_feature_settings(&self) -> Option<(String, PanelSettings)> {
        let (panel, is_new) = self.preset_panel()?;
        is_new.then(|| (panel.command_id.clone(), panel_settings(&panel)))
    }

    /// Keep the settings of a feature that the part accepted.
    pub(super) fn note_used_settings(&mut self, used: Option<(String, PanelSettings)>) {
        let Some((command, settings)) = used else {
            return;
        };
        self.frame.panel_presets.note_used(&command, settings);
        if let Err(cause) = self.keep_presets() {
            self.status_message = cause;
        }
    }

    /// A choice can show other fields, thus the choices go in before the sizes.
    fn take_settings(&mut self, settings: PanelSettings) {
        let is_size = |value: &PresetValue| matches!(value, PresetValue::Expression(_));
        let (sizes, choices): (Vec<_>, Vec<_>) =
            settings.into_iter().partition(|(_, value)| is_size(value));
        for (field, value) in choices.into_iter().chain(sizes) {
            self.apply_panel_field_change(&field, value.into());
        }
    }

    /// Without an options file the presets stay in effect for this session.
    pub(super) fn keep_presets(&self) -> Result<(), String> {
        let Some(options) = &self.frame.prompt_prefs_path else {
            return Ok(());
        };
        prompt_preferences::save_section(options, SECTION, &self.frame.panel_presets)
    }
}
