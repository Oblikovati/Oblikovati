// SPDX-License-Identifier: GPL-2.0-only
//! Shared value types for `Workspace`: headless `CameraState` and typed `WorkspaceError`.

use oblikovati_api::{
    types::{
        DisplayModeEnum, ORTHOGRAPHIC_PROJECTION, ProjectionTypeEnum, SHADED_WITH_EDGES_RENDERING,
    },
    wire::ShadowSettings,
};
use oblikovati_foundation::{DocumentId, DomainError};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fmt};

/// Headless camera state owned by [`crate::Workspace`] so canonical `view.*` wire methods work
/// without a viewport.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CameraState {
    pub eye: [f64; 3],
    pub target: [f64; 3],
    pub up: [f64; 3],
    pub fov_degrees: f64,
    pub orthographic: bool,
}

impl Default for CameraState {
    fn default() -> Self {
        Self {
            eye: [10.0, 10.0, 10.0],
            target: [0.0, 0.0, 0.0],
            up: [0.0, 1.0, 0.0],
            fov_degrees: 45.0,
            orthographic: true,
        }
    }
}

/// View, camera, projection, and display settings owned by [`crate::workspace_state::WorkspaceState`].
#[derive(Clone, Debug)]
pub(crate) struct WorkspaceViewState {
    pub(crate) camera: CameraState,
    pub(crate) camera_projection: ProjectionTypeEnum,
    pub(crate) document_cameras: BTreeMap<DocumentId, (CameraState, ProjectionTypeEnum)>,
    pub(crate) display_mode: DisplayModeEnum,
    pub(crate) shadows: ShadowSettings,
}

impl Default for WorkspaceViewState {
    fn default() -> Self {
        Self {
            camera: CameraState::default(),
            camera_projection: ORTHOGRAPHIC_PROJECTION,
            document_cameras: BTreeMap::new(),
            display_mode: SHADED_WITH_EDGES_RENDERING,
            shadows: ShadowSettings::default(),
        }
    }
}

impl WorkspaceViewState {
    pub(crate) fn saved_or_default(&self, id: DocumentId) -> (CameraState, ProjectionTypeEnum) {
        self.document_cameras
            .get(&id)
            .cloned()
            .unwrap_or_else(|| (CameraState::default(), ORTHOGRAPHIC_PROJECTION))
    }
}

/// Typed error returned by [`crate::Workspace`] lifecycle, I/O, and evaluation operations.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WorkspaceError {
    NotFound(String),
    Invalid(String),
    Io(String),
    Codec(String),
    Identity(String),
    Domain(String),
}

impl fmt::Display for WorkspaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(m)
            | Self::Invalid(m)
            | Self::Io(m)
            | Self::Codec(m)
            | Self::Identity(m)
            | Self::Domain(m) => f.write_str(m),
        }
    }
}

impl std::error::Error for WorkspaceError {}

impl From<DomainError> for WorkspaceError {
    fn from(value: DomainError) -> Self {
        Self::Domain(value.to_string())
    }
}
