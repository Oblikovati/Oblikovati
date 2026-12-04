// SPDX-License-Identifier: GPL-2.0-only
//! Shared Cucumber World and structured Studio/Display/Animation/Preferences/Utilities
//! domain state for M49 Wave 11-C Studio Menu (Part 1) BDD scenarios (#4260, #4261).

use super::harness::{MenuStudioOwner, new_part_owner};
use crate::files::MemoryDocumentFiles;
use oblikovati_model::named_view::NamedViewCamera;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_model::surfacing::studio::{DEFAULT_LAYER_ID, StudioShellState};
use oblikovati_viewport::ViewportScene;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub(super) struct SceneObject {
    pub id: String,
    pub kind: &'static str,
    pub visible: bool,
    pub picked: bool,
    pub templated: bool,
    pub bbox_only: bool,
    pub show_cvs: bool,
    pub show_hulls: bool,
    pub layer_id: u32,
    pub parent_group: Option<String>,
    pub patch: Option<NurbsSurfacePatch>,
    pub curve: Option<NurbsCurve3D>,
    pub draw_color: [f32; 4],
    pub line_width_px: f32,
    pub dashed_stale: bool,
}

impl SceneObject {
    pub fn surface(id: impl Into<String>, patch: NurbsSurfacePatch) -> Self {
        Self {
            id: id.into(),
            kind: "surface",
            visible: true,
            picked: false,
            templated: false,
            bbox_only: false,
            show_cvs: false,
            show_hulls: false,
            layer_id: DEFAULT_LAYER_ID,
            parent_group: None,
            patch: Some(patch),
            curve: None,
            draw_color: [0.72, 0.76, 0.82, 1.0],
            line_width_px: 1.0,
            dashed_stale: false,
        }
    }

    pub fn curve(id: impl Into<String>, curve: NurbsCurve3D) -> Self {
        Self {
            id: id.into(),
            kind: "curve",
            visible: true,
            picked: false,
            templated: false,
            bbox_only: false,
            show_cvs: false,
            show_hulls: false,
            layer_id: DEFAULT_LAYER_ID,
            parent_group: None,
            patch: None,
            curve: Some(curve),
            draw_color: [0.95, 0.82, 0.25, 1.0],
            line_width_px: 1.0,
            dashed_stale: false,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct AnimState {
    pub auto_keyframe: bool,
    pub current_frame: i32,
    pub playback_start: i32,
    pub playback_end: i32,
    /// `(object_id, channel)` -> set of keyed frame numbers
    pub keyframes: BTreeMap<(String, String), BTreeSet<i32>>,
    pub editor_open: bool,
    pub expressions: BTreeMap<String, String>,
    pub expression_refused: bool,
    pub cycle_report: Option<String>,
    pub motion_path_curve: Option<NurbsCurve3D>,
    pub motion_path_start_frame: i32,
    pub motion_path_end_frame: i32,
    pub motion_path_attached: bool,
    pub enabled_channels: BTreeSet<String>,
    pub use_parameter_control: bool,
    pub active_object: String,
    pub group_children: Vec<String>,
}

#[derive(Clone, Debug)]
pub(super) struct ViewportWindowState {
    pub name: String,
    pub camera: NamedViewCamera,
    pub hidden_categories: BTreeSet<String>,
    pub grid_visible: bool,
}

#[derive(Clone, Debug)]
pub(super) struct DisplayState {
    pub objects: BTreeMap<String, SceneObject>,
    pub groups: BTreeMap<String, bool>,
    pub chord_tolerance: f64,
    pub tessellation_grid: usize,
    pub last_scene: Option<ViewportScene>,
    pub curve_line_width_px: f32,
    pub double_line_width_px: f32,
    pub reference_color_rgba: [f32; 4],
    pub history_parent_curve: Option<String>,
    pub history_child_surface: Option<String>,
    pub history_update_count: usize,
    pub shaded_aa_enabled: bool,
    pub gpu_max_aa_samples: u32,
    pub active_aa_samples: u32,
    pub warnings: Vec<String>,
    pub wireframe_aa_enabled: bool,
    pub windows: BTreeMap<String, ViewportWindowState>,
    pub surface_transparency_pct: f32,
    pub xray_categories: BTreeSet<String>,
    pub last_pick_result: Option<String>,
    pub last_snap_result: Option<String>,
    pub toggle_type: String,
    pub toggle_scope: String,
}

impl Default for DisplayState {
    fn default() -> Self {
        Self {
            objects: BTreeMap::new(),
            groups: BTreeMap::new(),
            chord_tolerance: 0.05,
            tessellation_grid: 8,
            last_scene: None,
            curve_line_width_px: 1.0,
            double_line_width_px: 2.0,
            reference_color_rgba: [0.55, 0.55, 0.60, 1.0],
            history_parent_curve: None,
            history_child_surface: None,
            history_update_count: 0,
            shaded_aa_enabled: false,
            gpu_max_aa_samples: 8,
            active_aa_samples: 1,
            warnings: Vec::new(),
            wireframe_aa_enabled: false,
            windows: BTreeMap::new(),
            surface_transparency_pct: 0.0,
            xray_categories: BTreeSet::new(),
            last_pick_result: None,
            last_snap_result: None,
            toggle_type: String::new(),
            toggle_scope: String::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct PrefsState {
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
    pub saved_pref_sets: BTreeMap<String, (String, u32)>,
    pub guest_profile_active: bool,
    pub active_workspace: String,
    pub builtin_workspaces: BTreeSet<String>,
    pub workspace_palettes: Vec<String>,
    pub prompted_for_new_workspace_name: bool,
}

impl Default for PrefsState {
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

#[derive(Clone, Debug)]
pub(super) struct AddonEntry {
    pub name: String,
    pub max_host_version: u32,
    pub enabled: bool,
    pub greyed: bool,
    pub actions: Vec<String>,
}

#[derive(Clone, Debug)]
pub(super) struct PluginEntry {
    pub name: String,
    pub abi_version: u32,
    pub loaded: bool,
    pub tools: Vec<String>,
    pub info: String,
}

#[derive(Clone, Debug)]
pub(super) struct UtilState {
    pub host_version: u32,
    pub host_abi_version: u32,
    pub addons: Vec<AddonEntry>,
    pub app_manager_open: bool,
    pub log_entries: Vec<(&'static str, String)>,
    pub errlog_open: bool,
    pub show_errors: bool,
    pub show_warnings: bool,
    pub presets: BTreeMap<String, (f64, f64)>,
    pub exported_presets_json: Option<String>,
    pub plugins: Vec<PluginEntry>,
    pub available_plugin_tools: BTreeSet<String>,
}

impl Default for UtilState {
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
        }
    }
}

#[derive(cucumber::World)]
pub(super) struct MenuStudio1World {
    pub owner: MenuStudioOwner,
    pub files: MemoryDocumentFiles,
    pub studio: StudioShellState,
    pub anim: AnimState,
    pub display: DisplayState,
    pub prefs: PrefsState,
    pub util: UtilState,
}

impl std::fmt::Debug for MenuStudio1World {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MenuStudio1World")
            .field("layers", &self.studio.layers.len())
            .field("objects", &self.display.objects.len())
            .field("active_theme", &self.prefs.active_theme)
            .field("active_workspace", &self.prefs.active_workspace)
            .finish()
    }
}

impl Default for MenuStudio1World {
    fn default() -> Self {
        let (owner, files) = new_part_owner();
        Self {
            owner,
            files,
            studio: StudioShellState::default(),
            anim: AnimState::default(),
            display: DisplayState::default(),
            prefs: PrefsState::default(),
            util: UtilState::default(),
        }
    }
}
