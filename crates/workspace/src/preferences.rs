// SPDX-License-Identifier: GPL-2.0-only
//! User-scoped workspace preferences: keymap, marking menus, themes, UI scale, and options.

use oblikovati_assets::{
    AssetCodec, BuiltinAssetCatalog, ColorSchemeRegistry, ProjectAssetLibrary,
};
use oblikovati_command_core::{Keymap, MarkingMenus};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Named UI visual theme metadata stored in [`ThemeLibrary`].
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeDefinition {
    pub id: String,
    pub label: String,
    pub dark: bool,
}

/// User theme registry holding built-in and custom UI themes.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeLibrary {
    active_id: String,
    themes: BTreeMap<String, ThemeDefinition>,
}

impl Default for ThemeLibrary {
    fn default() -> Self {
        let mut themes = BTreeMap::new();
        insert_builtin_theme(&mut themes, "dark", "Dark", true);
        insert_builtin_theme(&mut themes, "light", "Light", false);
        Self {
            active_id: "dark".into(),
            themes,
        }
    }
}

impl ThemeLibrary {
    pub fn active_id(&self) -> &str {
        &self.active_id
    }

    pub fn active(&self) -> Option<&ThemeDefinition> {
        self.themes.get(&self.active_id)
    }

    pub fn list(&self) -> Vec<&ThemeDefinition> {
        self.themes.values().collect()
    }

    pub fn register(&mut self, theme: ThemeDefinition) {
        self.themes.insert(theme.id.clone(), theme);
    }

    pub fn set_active(&mut self, id: &str) -> Result<(), String> {
        if !self.themes.contains_key(id) {
            return Err(format!("theme {id:?}: expected a registered theme id"));
        }
        self.active_id = id.to_owned();
        Ok(())
    }
}

fn insert_builtin_theme(
    themes: &mut BTreeMap<String, ThemeDefinition>,
    id: &str,
    label: &str,
    dark: bool,
) {
    themes.insert(
        id.into(),
        ThemeDefinition {
            id: id.into(),
            label: label.into(),
            dark,
        },
    );
}

/// Validated UI scale factor constrained to ergonomic bounds (`0.5`..=`4.0`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiScale {
    factor: f64,
}

impl Default for UiScale {
    fn default() -> Self {
        Self { factor: 1.0 }
    }
}

impl UiScale {
    pub const MIN: f64 = 0.5;
    pub const MAX: f64 = 4.0;

    pub fn new(factor: f64) -> Result<Self, String> {
        if !factor.is_finite() || !(Self::MIN..=Self::MAX).contains(&factor) {
            return Err(format!(
                "ui scale {factor}: expected finite factor in {}..={}",
                Self::MIN,
                Self::MAX
            ));
        }
        Ok(Self { factor })
    }

    pub const fn factor(self) -> f64 {
        self.factor
    }
}

/// Application-wide user options shared across headless and interactive shells.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplicationOptions {
    pub undo_depth: usize,
    pub auto_recompute_downstream: bool,
    pub default_length_unit: String,
    pub default_angle_unit: String,
}

impl Default for ApplicationOptions {
    fn default() -> Self {
        Self {
            undo_depth: 128,
            auto_recompute_downstream: true,
            default_length_unit: "mm".into(),
            default_angle_unit: "deg".into(),
        }
    }
}

/// Complete preference and shared asset store owned by [`crate::Workspace`].
pub struct WorkspacePreferences {
    pub keymap: Keymap,
    pub marking_menus: MarkingMenus,
    pub themes: ThemeLibrary,
    pub ui_scale: UiScale,
    pub options: ApplicationOptions,
    pub color_schemes: ColorSchemeRegistry,
    pub project_assets: ProjectAssetLibrary,
    pub builtin_assets: BuiltinAssetCatalog,
}

impl Default for WorkspacePreferences {
    fn default() -> Self {
        Self {
            keymap: Keymap::desktop_defaults(),
            marking_menus: MarkingMenus::default(),
            themes: ThemeLibrary::default(),
            ui_scale: UiScale::default(),
            options: ApplicationOptions::default(),
            color_schemes: ColorSchemeRegistry::default(),
            project_assets: ProjectAssetLibrary::default(),
            builtin_assets: AssetCodec::load_builtin_catalog()
                .expect("embedded asset catalog is valid"),
        }
    }
}
