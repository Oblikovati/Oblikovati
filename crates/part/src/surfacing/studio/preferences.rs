// SPDX-License-Identifier: GPL-2.0-only
//! Studio user preferences, help context, layouts, clutch keys, construction tolerances,
//! autosave deferral, hotkeys, marking menus, performance, selection options, and workspaces
//! (Milestone M49; Refs #4260, #4261).

use std::collections::{BTreeMap, BTreeSet};

/// Saved named Studio preference set snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudioPreferenceSet {
    pub theme: String,
    pub autosave_interval_min: u32,
}

/// Studio preferences and UI configuration state owned by the desktop shell.
#[derive(Clone, Debug)]
pub struct StudioPreferencesState {
    pub active_option_window: Option<String>,
    pub opened_help_topic: Option<String>,
    pub layout_name: String,
    pub layout_grid: (usize, usize),
    pub clutch_keys: BTreeMap<String, String>,
    pub clutch_conflict_field_red: bool,
    pub clutch_conflict_choices: Vec<String>,
    pub active_theme: String,
    pub builtin_themes: BTreeMap<String, [f32; 3]>,
    pub custom_themes: BTreeMap<String, [f32; 3]>,
    pub pos_tol_mm: f64,
    pub tan_tol_deg: f64,
    pub curve_fit_dist_value: f64,
    pub main_units: String,
    pub autosave_interval_min: u32,
    pub autosave_writes: usize,
    pub dragging_cv: bool,
    pub autosave_deferred: bool,
    pub hotkeys: BTreeMap<String, String>,
    pub text_field_focused: bool,
    pub invoked_tool: Option<String>,
    pub marking_menus: BTreeMap<String, Vec<String>>,
    pub active_marking_menu: String,
    pub short_menus: bool,
    pub hidden_in_short_menu: BTreeSet<String>,
    pub history_update_on_release: bool,
    pub drag_in_progress: bool,
    pub pick_allowed_kinds: BTreeSet<String>,
    pub select_by_surface_interior: bool,
    pub hole_center_cm: [f64; 2],
    pub hole_radius_cm: f64,
    pub saved_pref_sets: BTreeMap<String, StudioPreferenceSet>,
    pub guest_profile_active: bool,
    pub active_workspace: String,
    pub builtin_workspaces: BTreeSet<String>,
    pub workspace_palettes: Vec<String>,
    pub prompted_for_new_workspace_name: bool,
}

impl Default for StudioPreferencesState {
    fn default() -> Self {
        let mut clutch_keys = BTreeMap::new();
        clutch_keys.insert("Tumble".into(), "Shift+Alt+LMB".into());
        clutch_keys.insert("Track".into(), "Shift+Alt+MMB".into());
        clutch_keys.insert("Dolly".into(), "Shift+Alt+RMB".into());

        let mut builtin_themes = BTreeMap::new();
        builtin_themes.insert("Light".into(), [0.92, 0.93, 0.95]);
        builtin_themes.insert("Dark".into(), [0.14, 0.15, 0.17]);
        builtin_themes.insert("Dark Gray Color".into(), [0.22, 0.23, 0.25]);

        let mut marking_menus = BTreeMap::new();
        marking_menus.insert("Default".into(), vec!["Move".into(), "Rotate".into()]);

        let mut pick_allowed_kinds = BTreeSet::new();
        pick_allowed_kinds.insert("surface".into());
        pick_allowed_kinds.insert("curve".into());

        let mut builtin_workspaces = BTreeSet::new();
        builtin_workspaces.insert("Default".into());
        builtin_workspaces.insert("Modeling".into());
        builtin_workspaces.insert("Subdivision".into());

        Self {
            active_option_window: None,
            opened_help_topic: None,
            layout_name: "Single Perspective".into(),
            layout_grid: (1, 1),
            clutch_keys,
            clutch_conflict_field_red: false,
            clutch_conflict_choices: Vec::new(),
            active_theme: "Light".into(),
            builtin_themes,
            custom_themes: BTreeMap::new(),
            pos_tol_mm: 0.01,
            tan_tol_deg: 0.1,
            curve_fit_dist_value: 0.01,
            main_units: "mm".into(),
            autosave_interval_min: 15,
            autosave_writes: 0,
            dragging_cv: false,
            autosave_deferred: false,
            hotkeys: BTreeMap::new(),
            text_field_focused: false,
            invoked_tool: None,
            marking_menus,
            active_marking_menu: "Default".into(),
            short_menus: false,
            hidden_in_short_menu: BTreeSet::new(),
            history_update_on_release: false,
            drag_in_progress: false,
            pick_allowed_kinds,
            select_by_surface_interior: false,
            hole_center_cm: [5.0, 5.0],
            hole_radius_cm: 1.5,
            saved_pref_sets: BTreeMap::new(),
            guest_profile_active: false,
            active_workspace: "Default".into(),
            builtin_workspaces,
            workspace_palettes: vec!["Surfaces".into(), "Curves".into()],
            prompted_for_new_workspace_name: false,
        }
    }
}

impl StudioPreferencesState {
    /// Open the main help index.
    pub fn open_help_index(&mut self) {
        self.opened_help_topic = Some("index".into());
    }

    /// Open context-sensitive help (F1) for `active_option_window`, falling back to `"index"`.
    pub fn open_context_help(&mut self) {
        let topic = self
            .active_option_window
            .clone()
            .unwrap_or_else(|| "index".into());
        self.opened_help_topic = Some(topic);
    }

    /// Assign a clutch key combination to `action`, flagging conflicts with Swap/Cancel options.
    pub fn assign_clutch_key(&mut self, action: &str, combo: &str) -> bool {
        let conflict = self
            .clutch_keys
            .iter()
            .any(|(k, v)| k != action && v == combo);
        if conflict {
            self.clutch_conflict_field_red = true;
            self.clutch_conflict_choices = vec!["Swap".into(), "Cancel".into()];
            false
        } else {
            self.clutch_keys
                .insert(action.to_string(), combo.to_string());
            self.clutch_conflict_field_red = false;
            self.clutch_conflict_choices.clear();
            true
        }
    }

    /// Duplicate the active built-in theme into a custom copy without modifying built-ins.
    pub fn customize_active_theme(&mut self) -> Option<String> {
        let base_name = self.active_theme.clone();
        let bg = *self.builtin_themes.get(&base_name)?;
        let custom_name = format!("{base_name} (Custom)");
        self.custom_themes.insert(custom_name.clone(), bg);
        self.active_theme = custom_name.clone();
        Some(custom_name)
    }

    /// Change main length units (`"mm"` <-> `"cm"`), scaling `curve_fit_dist_value`.
    pub fn set_main_units(&mut self, unit: &str) {
        if self.main_units == "mm" && unit == "cm" {
            self.curve_fit_dist_value *= 0.1;
        } else if self.main_units == "cm" && unit == "mm" {
            self.curve_fit_dist_value *= 10.0;
        }
        self.main_units = unit.to_string();
    }

    /// Release an active CV drag, flushing any deferred autosave.
    pub fn release_cv_drag(&mut self) -> bool {
        self.dragging_cv = false;
        if self.autosave_deferred {
            self.autosave_writes += 1;
            self.autosave_deferred = false;
            true
        } else {
            false
        }
    }

    /// Press a hotkey; ignored when `text_field_focused` is true.
    pub fn press_hotkey(&mut self, key: &str) -> Option<String> {
        if self.text_field_focused {
            self.invoked_tool = None;
            return None;
        }
        self.invoked_tool = self.hotkeys.get(key).cloned();
        self.invoked_tool.clone()
    }

    /// Delete the active custom marking menu set, falling back to `"Default"`.
    pub fn delete_active_marking_menu(&mut self) -> bool {
        let active = self.active_marking_menu.clone();
        if active != "Default" {
            self.marking_menus.remove(&active);
            self.active_marking_menu = "Default".into();
            true
        } else {
            false
        }
    }

    /// Switch to short menus (hiding advanced tools from menus while keeping hotkeys active).
    pub fn enable_short_menus(&mut self) {
        self.short_menus = true;
        self.hidden_in_short_menu.insert("Freeform Blend".into());
    }

    /// Restrict picking to a single object kind (e.g. `"surface"`).
    pub fn restrict_pick_to_kind(&mut self, kind: &str) {
        self.pick_allowed_kinds.clear();
        self.pick_allowed_kinds.insert(kind.to_string());
    }

    /// Test whether a click at `[x, y]` cm hits a trimmed surface with a circular hole.
    pub fn hit_test_trimmed_surface(&self, click_cm: [f64; 2]) -> bool {
        let dx = click_cm[0] - self.hole_center_cm[0];
        let dy = click_cm[1] - self.hole_center_cm[1];
        dx.hypot(dy) >= self.hole_radius_cm
    }

    /// Save the current theme & autosave interval as a named preference set, then reset to defaults.
    pub fn save_preference_set_and_reset(&mut self, name: &str) {
        self.saved_pref_sets.insert(
            name.to_string(),
            StudioPreferenceSet {
                theme: self.active_theme.clone(),
                autosave_interval_min: self.autosave_interval_min,
            },
        );
        self.active_theme = "Light".into();
        self.autosave_interval_min = 15;
    }

    /// Restore a previously saved named preference set.
    pub fn restore_preference_set(&mut self, name: &str) -> bool {
        if let Some(set) = self.saved_pref_sets.get(name).cloned() {
            self.active_theme = set.theme;
            self.autosave_interval_min = set.autosave_interval_min;
            true
        } else {
            false
        }
    }

    /// Simulate application restart (Guest Profile resets to factory defaults).
    pub fn restart_session(&mut self) {
        if self.guest_profile_active {
            self.active_theme = "Light".into();
        }
    }

    /// Switch to the named Studio workspace and update its associated palettes/shelves.
    pub fn switch_workspace(&mut self, workspace: &str) {
        self.active_workspace = workspace.to_string();
        self.workspace_palettes = match workspace {
            "Subdivision" => vec![
                "Subdivision Primitives".into(),
                "Subdivision Modeling".into(),
                "Subdivision Shelf".into(),
            ],
            "Visualization" => vec![
                "Shaders".into(),
                "Lighting".into(),
                "Diagnostic Shading".into(),
            ],
            _ => vec!["Surfaces".into(), "Curves".into()],
        };
    }

    /// Attempt to save the active workspace; built-in workspaces prompt for a new name.
    pub fn request_save_workspace(&mut self) -> bool {
        if self.builtin_workspaces.contains(&self.active_workspace) {
            self.prompted_for_new_workspace_name = true;
            false
        } else {
            self.prompted_for_new_workspace_name = false;
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clutch_conflict_sets_red_and_swap_cancel() {
        let mut prefs = StudioPreferencesState::default();
        assert!(!prefs.assign_clutch_key("Track", "Shift+Alt+LMB"));
        assert!(prefs.clutch_conflict_field_red);
        assert_eq!(prefs.clutch_conflict_choices, vec!["Swap", "Cancel"]);
    }

    #[test]
    fn unit_conversion_scales_curve_fit_distance() {
        let mut prefs = StudioPreferencesState {
            curve_fit_dist_value: 0.1,
            main_units: "mm".into(),
            ..Default::default()
        };
        prefs.set_main_units("cm");
        assert!((prefs.curve_fit_dist_value - 0.01).abs() < 1e-12);
    }

    #[test]
    fn builtin_workspace_save_prompts_for_new_name() {
        let mut prefs = StudioPreferencesState::default();
        assert!(!prefs.request_save_workspace());
        assert!(prefs.prompted_for_new_workspace_name);
    }
}
