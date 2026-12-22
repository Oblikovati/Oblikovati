// SPDX-License-Identifier: GPL-2.0-only
//! User-scoped workspace preferences: keymap, marking menus, themes, UI scale, and options.

use oblikovati_assets::{
    AssetCodec, BuiltinAssetCatalog, ColorSchemeRegistry, ProjectAssetLibrary,
};
use oblikovati_command_core::{Keymap, MarkingMenus, ThemeLibrary};
use serde::{Deserialize, Serialize};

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
            themes: ThemeLibrary::new(Vec::new(), "Dark").expect("embedded themes are valid"),
            ui_scale: UiScale::default(),
            options: ApplicationOptions::default(),
            color_schemes: ColorSchemeRegistry::default(),
            project_assets: ProjectAssetLibrary::default(),
            builtin_assets: AssetCodec::load_builtin_catalog()
                .expect("embedded asset catalog is valid"),
        }
    }
}
