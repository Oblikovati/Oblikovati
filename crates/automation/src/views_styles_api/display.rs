// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `display.*` and `document.*DisplaySettings`.

use crate::{decode, encode};
use oblikovati_api::{
    Error,
    types::{
        ABOVE_SHADOW, AUTOMATIC_COLOR_SOURCE, BLENDING_TRANSPARENCY, CULL_NONE, Color,
        DEFAULT_DISPLAY_MODE_SOURCE, GRADIENT_BACKGROUND, INTERACTIVE_RAY_TRACING_QUALITY,
        MEDIUM_DISPLAY_QUALITY, NO_GROUND_SHADOW, ORTHOGRAPHIC_PROJECTION,
        SHADED_WITH_EDGES_RENDERING,
    },
    wire::{
        DisplayModeOptionsView, DisplaySettingsView, GetDisplaySettingsArgs, GroundPlaneView,
        SetDisplaySettingsArgs, ShadedDisplayModeOptionsView, WireframeDisplayModeOptionsView,
    },
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::collections::BTreeMap;

pub(crate) struct DisplayState {
    options: DisplayModeOptionsView,
    per_document: BTreeMap<u64, DisplaySettingsView>,
}

impl Default for DisplayState {
    fn default() -> Self {
        Self {
            options: default_display_options(),
            per_document: BTreeMap::new(),
        }
    }
}

fn default_edge_color() -> Color {
    Color {
        r: 40,
        g: 40,
        b: 40,
        opacity: 1.0,
        source: AUTOMATIC_COLOR_SOURCE,
    }
}

fn default_display_options() -> DisplayModeOptionsView {
    DisplayModeOptionsView {
        display_quality: MEDIUM_DISPLAY_QUALITY,
        view_transition_time: 0.4,
        minimum_frame_rate: 10.0,
        hidden_line_dimming_percent: 30,
        edge_color: default_edge_color(),
        new_window_display_mode: SHADED_WITH_EDGES_RENDERING,
        new_window_projection: ORTHOGRAPHIC_PROJECTION,
        back_face_culling: CULL_NONE,
        use_ray_tracing: false,
        ray_tracing_quality: INTERACTIVE_RAY_TRACING_QUALITY,
        shaded: ShadedDisplayModeOptionsView {
            edge_display: true,
            edge_color: default_edge_color(),
            silhouettes: false,
            transparency_type: BLENDING_TRANSPARENCY,
        },
        wireframe: WireframeDisplayModeOptionsView {
            depth_dimming: true,
            silhouettes: false,
            dimmed_hidden_edges: true,
        },
    }
}

fn default_display_settings() -> DisplaySettingsView {
    DisplaySettingsView {
        background_type: GRADIENT_BACKGROUND,
        edge_color: default_edge_color(),
        depth_dimming: false,
        display_silhouettes: false,
        hidden_line_dimming_percent: 30,
        new_window_display_mode: SHADED_WITH_EDGES_RENDERING,
        display_mode_source: DEFAULT_DISPLAY_MODE_SOURCE,
        new_window_projection: ORTHOGRAPHIC_PROJECTION,
        ground_plane: GroundPlaneView {
            visible: false,
            color: Color {
                r: 200,
                g: 200,
                b: 200,
                opacity: 0.5,
                source: AUTOMATIC_COLOR_SOURCE,
            },
            height_offset: 0.0,
            display_grid_lines: true,
            minor_grid_line_spacing: 1.0,
            minor_lines_per_major_grid_line: 10,
            opacity: 0.5,
            reflectivity: 0.25,
        },
        ground_shadow: NO_GROUND_SHADOW,
        shadow_direction: ABOVE_SHADOW,
        show_ground_reflections: false,
        show_object_shadows: false,
        show_ambient_shadows: false,
        textures_on: true,
    }
}

fn parse_doc_id<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    raw: &str,
) -> Result<u64, Error> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(files.workspace().active_document().unwrap_or(0));
    }
    trimmed.parse::<u64>().map_err(|err| {
        Error(format!(
            "display settings: invalid document id {raw:?}: {err}"
        ))
    })
}

impl DisplayState {
    pub(crate) fn get_options(&self) -> Result<Vec<u8>, Error> {
        encode(&self.options)
    }

    pub(crate) fn set_options(&mut self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        let options: DisplayModeOptionsView = decode(method, request)?;
        self.options = options.clone();
        encode(&options)
    }

    pub(crate) fn get_settings<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &self,
        files: &FileWorkspace<O, W, F>,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: GetDisplaySettingsArgs = decode(method, request)?;
        let doc_id = parse_doc_id(files, &args.document)?;
        let settings = self
            .per_document
            .get(&doc_id)
            .cloned()
            .unwrap_or_else(default_display_settings);
        encode(&settings)
    }

    pub(crate) fn set_settings<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: SetDisplaySettingsArgs = decode(method, request)?;
        let doc_id = parse_doc_id(files, &args.document)?;
        self.per_document.insert(doc_id, args.settings.clone());
        encode(&args.settings)
    }
}
