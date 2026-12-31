// SPDX-License-Identifier: GPL-2.0-only
//! Headless shell, UI chrome, document-settings, view, and preference state owned by
//! [`crate::workspace_state::WorkspaceState`] for [`crate::WorkspaceHost`].

use oblikovati_api::{
    types::{
        BASE_ENVIRONMENT, Environment, GRAPHICS_VIEW_TYPE, LAYOUT_SINGLE, ORTHOGRAPHIC_PROJECTION,
        SHADED_WITH_EDGES_RENDERING, SKETCH_ENVIRONMENT, STARTUP_EMPTY_WORKSPACE, THUMBNAIL_NONE,
        ViewLayout, WINDOW_NORMAL,
    },
    wire::{
        CameraView, ContextMenuItemSpec, DisplayModeOptionsView, DisplayOptionsView,
        DisplaySettingsView, EnvironmentInfo, EnvironmentSpec, GeneralOptionsView,
        ObjectVisibilityView, PartOptionsView, SaveOptionsView, ViewFrameInfo, ViewInfo,
        WorkspaceLayoutSpec,
    },
};
use oblikovati_command_core::SketchApplicationOptions;
use oblikovati_foundation::DocumentId;
use oblikovati_storage::ViewOptics;
use std::collections::BTreeMap;

/// Per-document view tabs, layout, and named camera snapshots.
#[derive(Clone, Debug)]
pub(crate) struct DocumentViewsState {
    pub(crate) views: Vec<ViewInfo>,
    /// The window number of each view; it stays when another view closes.
    pub(crate) numbers: Vec<u32>,
    /// The scales and the planes of each view, which the wire form of its camera does not have.
    pub(crate) optics: Vec<ViewOptics>,
    pub(crate) active_index: usize,
    pub(crate) layout: ViewLayout,
    pub(crate) named: BTreeMap<String, CameraView>,
}

impl DocumentViewsState {
    pub(crate) fn new_with_camera(
        camera: CameraView,
        display_mode: oblikovati_api::types::DisplayModeEnum,
    ) -> Self {
        Self {
            views: vec![first_view(camera, display_mode)],
            numbers: vec![1],
            optics: vec![ViewOptics::default()],
            active_index: 0,
            layout: LAYOUT_SINGLE,
            named: BTreeMap::new(),
        }
    }

    /// Add a view at the end, with the next free window number.
    pub(crate) fn push_view(&mut self, view: ViewInfo, optics: ViewOptics) {
        let number = self.numbers.iter().max().map_or(1, |highest| highest + 1);
        self.numbers.push(number);
        self.optics.push(optics);
        self.views.push(view);
    }

    pub(crate) fn bring_to_front(&mut self, index: usize) {
        self.active_index = index;
        for (place, view) in self.views.iter_mut().enumerate() {
            view.index = place as i64;
            view.active = place == index;
        }
    }
}

fn first_view(
    camera: CameraView,
    display_mode: oblikovati_api::types::DisplayModeEnum,
) -> ViewInfo {
    ViewInfo {
        index: 0,
        name: "View 1".into(),
        active: true,
        view_type: GRAPHICS_VIEW_TYPE,
        camera,
        display_mode,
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
    pub(crate) document_display_settings: BTreeMap<DocumentId, DisplaySettingsView>,
}

/// Complete application-shell wire state held on `WorkspaceState`.
pub(crate) struct ShellHostState {
    pub(crate) display_mode_options: DisplayModeOptionsView,
    pub(crate) general_options: GeneralOptionsView,
    pub(crate) display_options: DisplayOptionsView,
    pub(crate) sketch_options: SketchApplicationOptions,
    pub(crate) part_options: PartOptionsView,
    pub(crate) save_options: SaveOptionsView,
    pub(crate) active_locale: String,
    pub(crate) status_text: String,
    pub(crate) object_visibility: ObjectVisibilityView,
    pub(crate) registered_environments: Vec<(Environment, String)>,
    pub(crate) window_frame: ViewFrameInfo,
    pub(crate) stores: ShellDocumentStores,
}

impl Default for ShellHostState {
    fn default() -> Self {
        Self::with_defaults()
    }
}

impl ShellHostState {
    fn with_defaults() -> Self {
        Self {
            display_mode_options: default_display_mode_options(),
            general_options: default_general_options(),
            display_options: default_display_options(),
            sketch_options: SketchApplicationOptions::default(),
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
        let parallel_active = self.stores.active_parallel_env.is_some();
        let mut out: Vec<EnvironmentInfo> = self
            .registered_environments
            .iter()
            .map(|(env, name)| base_env_info(*env, name, !parallel_active && *env == active_env))
            .collect();
        for spec in &self.stores.parallel_environments {
            let active = self.stores.active_parallel_env.as_deref() == Some(spec.id.as_str());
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

fn default_display_mode_options() -> DisplayModeOptionsView {
    DisplayModeOptionsView {
        new_window_display_mode: SHADED_WITH_EDGES_RENDERING,
        new_window_projection: ORTHOGRAPHIC_PROJECTION,
        ..DisplayModeOptionsView::default()
    }
}

/// The application always started with Home, thus a new part is a choice of the person.
fn default_general_options() -> GeneralOptionsView {
    GeneralOptionsView {
        startup_action: STARTUP_EMPTY_WORKSPACE,
    }
}

fn default_display_options() -> DisplayOptionsView {
    DisplayOptionsView {
        color_scheme: "Dark".into(),
        view_cube_hidden: false,
        compass_hidden: true,
        lock_to_selection: false,
        cube_inactive_opacity: 0.5,
        cube_size_px: 120,
        cube_corner: 0,
    }
}

fn default_part_options() -> PartOptionsView {
    PartOptionsView {
        // The kernel makes a flat face where three chamfers meet, and no pointed corner.
        chamfer_flat_corners: true,
        look_at_sketch_plane: Some(Box::new(true)),
        startup_sketch_plane: None,
    }
}

fn default_save_options() -> SaveOptionsView {
    SaveOptionsView {
        thumbnail: THUMBNAIL_NONE,
        save_dependents: false,
        old_versions_to_keep: 0,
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
