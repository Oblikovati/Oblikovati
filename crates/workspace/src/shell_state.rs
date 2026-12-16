// SPDX-License-Identifier: GPL-2.0-only
//! Headless shell, UI chrome, document-settings, view, and preference state owned by
//! [`crate::workspace_state::WorkspaceState`] for [`crate::WorkspaceHost`].

use oblikovati_api::{
    types::{
        BASE_ENVIRONMENT, Environment, GRAPHICS_VIEW_TYPE, LAYOUT_SINGLE, SKETCH_ENVIRONMENT,
        STARTUP_NEW_PART, SketchSettings, Variant, ViewLayout, WINDOW_NORMAL,
    },
    wire::{
        CameraView, ContextMenuItemSpec, DisplayModeOptionsView, DisplayOptionsView,
        DisplaySettingsView, EnvironmentInfo, EnvironmentSpec, GeneralOptionsView,
        HeadsUpDisplayOptionsView, ObjectVisibilityView, PartOptionsView, SaveOptionsView,
        SketchOptionsView, ViewFrameInfo, ViewInfo, WorkspaceLayoutSpec,
    },
};
use oblikovati_foundation::DocumentId;
use std::collections::BTreeMap;

/// Per-document view tabs, layout, and named camera snapshots.
#[derive(Clone, Debug)]
pub(crate) struct DocumentViewsState {
    pub(crate) views: Vec<ViewInfo>,
    pub(crate) active_index: usize,
    pub(crate) layout: ViewLayout,
    pub(crate) named: BTreeMap<String, CameraView>,
}

impl DocumentViewsState {
    pub(crate) fn new_with_camera(
        camera: CameraView,
        display_mode: oblikovati_api::types::DisplayModeEnum,
    ) -> Self {
        let initial = ViewInfo {
            index: 0,
            name: "View 1".into(),
            active: true,
            view_type: GRAPHICS_VIEW_TYPE,
            camera,
            display_mode,
        };
        Self {
            views: vec![initial],
            active_index: 0,
            layout: LAYOUT_SINGLE,
            named: BTreeMap::new(),
        }
    }
}

/// Default-initialized document and environment maps held inside [`ShellHostState`].
#[derive(Default)]
pub(crate) struct ShellDocumentStores {
    pub(crate) workspace_layout: WorkspaceLayoutSpec,
    pub(crate) saved_layout_before_env: Option<WorkspaceLayoutSpec>,
    pub(crate) parallel_environments: Vec<EnvironmentSpec>,
    pub(crate) active_parallel_env: Option<String>,
    pub(crate) context_menus: BTreeMap<(String, String), Vec<ContextMenuItemSpec>>,
    pub(crate) document_views: BTreeMap<DocumentId, DocumentViewsState>,
    pub(crate) document_properties: BTreeMap<DocumentId, BTreeMap<(String, String), Variant>>,
    pub(crate) document_display_settings: BTreeMap<DocumentId, DisplaySettingsView>,
    pub(crate) document_sketch_settings: BTreeMap<DocumentId, SketchSettings>,
}

/// Complete application-shell wire state held on `WorkspaceState`.
pub(crate) struct ShellHostState {
    pub(crate) hud_options: HeadsUpDisplayOptionsView,
    pub(crate) display_mode_options: DisplayModeOptionsView,
    pub(crate) general_options: GeneralOptionsView,
    pub(crate) display_options: DisplayOptionsView,
    pub(crate) sketch_options: SketchOptionsView,
    pub(crate) part_options: PartOptionsView,
    pub(crate) save_options: SaveOptionsView,
    pub(crate) active_locale: String,
    pub(crate) status_text: String,
    pub(crate) object_visibility: ObjectVisibilityView,
    pub(crate) registered_environments: Vec<(Environment, String)>,
    pub(crate) window_frame: ViewFrameInfo,
    pub(crate) stores: ShellDocumentStores,
}

impl std::ops::Deref for ShellHostState {
    type Target = ShellDocumentStores;

    fn deref(&self) -> &Self::Target {
        &self.stores
    }
}

impl std::ops::DerefMut for ShellHostState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.stores
    }
}

impl Default for ShellHostState {
    fn default() -> Self {
        Self::with_defaults()
    }
}

impl ShellHostState {
    fn with_defaults() -> Self {
        Self {
            hud_options: default_hud_options(),
            display_mode_options: DisplayModeOptionsView::default(),
            general_options: default_general_options(),
            display_options: default_display_options(),
            sketch_options: default_sketch_options(),
            part_options: default_part_options(),
            save_options: default_save_options(),
            active_locale: detect_system_locale(),
            status_text: "Ready".into(),
            object_visibility: default_object_visibility(),
            registered_environments: default_environments(),
            window_frame: default_window_frame(),
            stores: ShellDocumentStores::default(),
        }
    }

    pub(crate) fn update_window_frame(&mut self, width: i64, height: i64) {
        if width > 0 && height > 0 {
            self.window_frame.width = width;
            self.window_frame.height = height;
        }
    }

    pub(crate) fn live_window_frame(&self, active_doc_name: Option<&str>) -> ViewFrameInfo {
        let mut frame = self.window_frame.clone();
        frame.caption = match active_doc_name {
            Some(name) if !name.is_empty() => format!("Oblikovati - {name}"),
            _ => "Oblikovati".into(),
        };
        frame
    }

    pub(crate) fn environment_infos(&self, active_env: Environment) -> Vec<EnvironmentInfo> {
        let parallel_active = self.active_parallel_env.is_some();
        let mut out: Vec<EnvironmentInfo> = self
            .registered_environments
            .iter()
            .map(|(env, name)| base_env_info(*env, name, !parallel_active && *env == active_env))
            .collect();
        for spec in &self.parallel_environments {
            let active = self.active_parallel_env.as_deref() == Some(spec.id.as_str());
            out.push(parallel_env_info(spec, active));
        }
        out
    }
}

fn base_env_info(environment: Environment, name: &str, active: bool) -> EnvironmentInfo {
    EnvironmentInfo {
        environment,
        id: String::new(),
        name: name.to_owned(),
        exit_label: String::new(),
        icon_svg: String::new(),
        ribbons: None,
        active,
    }
}

fn parallel_env_info(spec: &EnvironmentSpec, active: bool) -> EnvironmentInfo {
    EnvironmentInfo {
        environment: BASE_ENVIRONMENT,
        id: spec.id.clone(),
        name: spec.display_name.clone(),
        exit_label: spec.exit_label.clone(),
        icon_svg: spec.icon_svg.clone(),
        ribbons: spec.ribbons.clone(),
        active,
    }
}

pub(crate) fn detect_system_locale() -> String {
    for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(raw) = std::env::var(key)
            && let Some(tag) = normalize_locale_tag(&raw)
        {
            return tag;
        }
    }
    "en-US".into()
}

fn normalize_locale_tag(raw: &str) -> Option<String> {
    let base = raw
        .trim()
        .split(['.', '@'])
        .next()
        .unwrap_or("")
        .replace('_', "-");
    if base.is_empty() || base.eq_ignore_ascii_case("C") || base.eq_ignore_ascii_case("POSIX") {
        return None;
    }
    Some(base)
}

fn default_general_options() -> GeneralOptionsView {
    GeneralOptionsView {
        startup_action: STARTUP_NEW_PART,
    }
}

fn default_hud_options() -> HeadsUpDisplayOptionsView {
    HeadsUpDisplayOptionsView {
        enabled: true,
        pointer_input_enabled: true,
        pointer_input_in_cartesian_coordinates: true,
        dimension_input_enabled: true,
        dimension_input_in_cartesian_coordinates: true,
        create_dimensions_on_value_input: true,
    }
}

fn default_display_options() -> DisplayOptionsView {
    DisplayOptionsView {
        color_scheme: "Dark".into(),
        view_cube_hidden: false,
        compass_hidden: false,
        lock_to_selection: false,
        cube_inactive_opacity: 0.5,
        cube_size_px: 120,
        cube_corner: 0,
    }
}

fn default_sketch_options() -> SketchOptionsView {
    SketchOptionsView {
        grid_spacing_cm: 1.0,
        grid_visible: true,
        grid_major_every: 5,
        snap_to_points: true,
        snap_to_grid: false,
        auto_project_origin: true,
    }
}

fn default_part_options() -> PartOptionsView {
    PartOptionsView {
        chamfer_flat_corners: false,
        look_at_sketch_plane: Some(Box::new(true)),
        startup_sketch_plane: None,
    }
}

fn default_save_options() -> SaveOptionsView {
    SaveOptionsView {
        thumbnail: Default::default(),
        save_dependents: true,
        old_versions_to_keep: 1,
    }
}

fn default_object_visibility() -> ObjectVisibilityView {
    ObjectVisibilityView {
        work_planes: true,
        work_axes: true,
        work_points: true,
        sketches: true,
    }
}

fn default_environments() -> Vec<(Environment, String)> {
    vec![
        (BASE_ENVIRONMENT, "Model".into()),
        (SKETCH_ENVIRONMENT, "Sketch".into()),
    ]
}

fn default_window_frame() -> ViewFrameInfo {
    ViewFrameInfo {
        caption: "Oblikovati".into(),
        state: WINDOW_NORMAL,
        width: 1280,
        height: 720,
    }
}
