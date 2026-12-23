// SPDX-License-Identifier: GPL-2.0-only
//! What a new window shows first, and the display mode of each document (#4394).

use crate::{types::CameraState, workspace_state::WorkspaceState};
use oblikovati_api::{
    types::{
        DEFAULT_DISPLAY_MODE_SOURCE, DisplayModeEnum, ORTHOGRAPHIC_PROJECTION,
        OVERRIDE_DISPLAY_MODE_SOURCE, ProjectionTypeEnum,
    },
    wire::DisplaySettingsView,
};
use oblikovati_foundation::DocumentId;

impl WorkspaceState {
    /// The document in front keeps its mode when another one comes to the front.
    pub(crate) fn keep_display_mode(&mut self) {
        let mode = self.display_mode();
        if let Some(front) = self.session_scalars.active_document {
            self.session_scalars.document_modes.insert(front, mode);
        }
    }

    pub(crate) fn document_display_mode(&self, document: DocumentId) -> DisplayModeEnum {
        let modes = &self.session_scalars.document_modes;
        let new = self.shell.display_mode_options.new_window_display_mode;
        modes.get(&document).copied().unwrap_or(new)
    }

    pub(crate) fn set_document_display_mode(&mut self, id: DocumentId, mode: DisplayModeEnum) {
        match self.session_scalars.active_document == Some(id) {
            true => self.set_display_mode(mode),
            false => drop(self.session_scalars.document_modes.insert(id, mode)),
        }
    }

    /// The first camera of a document whose file has no camera.
    pub(crate) fn new_window_camera(&self) -> (CameraState, ProjectionTypeEnum) {
        camera_with(self.shell.display_mode_options.new_window_projection)
    }

    /// The settings of a document for its next windows; without own settings, the ones of the
    /// application.
    pub(crate) fn document_window_settings(&self, document: DocumentId) -> DisplaySettingsView {
        let options = &self.shell.display_mode_options;
        let own = self.shell.stores.document_display_settings.get(&document);
        match own.filter(|own| own.display_mode_source == OVERRIDE_DISPLAY_MODE_SOURCE) {
            Some(own) => own.clone(),
            None => DisplaySettingsView {
                display_mode_source: DEFAULT_DISPLAY_MODE_SOURCE,
                new_window_display_mode: options.new_window_display_mode,
                new_window_projection: options.new_window_projection,
                ..DisplaySettingsView::default()
            },
        }
    }
}

pub(crate) fn camera_with(projection: ProjectionTypeEnum) -> (CameraState, ProjectionTypeEnum) {
    let camera = CameraState {
        orthographic: projection == ORTHOGRAPHIC_PROJECTION,
        ..CameraState::default()
    };
    (camera, projection)
}
