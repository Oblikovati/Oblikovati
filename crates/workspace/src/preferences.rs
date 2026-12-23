// SPDX-License-Identifier: GPL-2.0-only
//! User-scoped workspace preferences: keymap, marking menus, themes, UI scale, and options.

use oblikovati_assets::{
    AssetCodec, BuiltinAssetCatalog, ColorSchemeRegistry, ProjectAssetLibrary,
};
use oblikovati_command_core::{Keymap, MarkingMenus, ThemeLibrary, UiScaleOptions};
use serde::{Deserialize, Serialize};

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
    /// Each change goes through [`crate::Workspace::change_keymap`], so that the keys obey it.
    pub(crate) keymap: Keymap,
    pub marking_menus: MarkingMenus,
    pub themes: ThemeLibrary,
    pub ui_scale: UiScaleOptions,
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
            ui_scale: UiScaleOptions::default(),
            options: ApplicationOptions::default(),
            color_schemes: ColorSchemeRegistry::default(),
            project_assets: ProjectAssetLibrary::default(),
            builtin_assets: AssetCodec::load_builtin_catalog()
                .expect("embedded asset catalog is valid"),
        }
    }
}
