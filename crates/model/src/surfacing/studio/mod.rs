// SPDX-License-Identifier: GPL-2.0-only
//! Studio shell state, Alias-style display layers, camera bookmarks, turntable
//! animation, material presets, and environment lighting rigs (Milestone M49 P4, #4260).

pub mod camera;
pub mod layer_ops;
pub mod layers;
pub mod scene_export;
pub mod scene_ops;
pub mod scene_types;
pub mod stage_workspace;
pub mod visualization;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod workspace_tests;

pub use camera::{
    BookmarkManager, CameraBookmark, TurntableAnimationSpec, interpolate_named_views,
};
pub use layer_ops::{LayerAssignUndoRecord, LayerFolder, LayerWorkspaceState};
pub use layers::{
    DEFAULT_LAYER_ID, DEFAULT_LAYER_NAME, DisplayLayer, DisplayLayerManager, LayerPickState,
};
pub use scene_export::{
    RapidPrototypeExportResult, SlcExportResult, StudioExportDialogOptions, SvgExportResult,
    export_curve_to_svg_beziers, export_mesh_rapid_prototype, export_mesh_slc,
    export_subd_cage_usda, import_subd_cage_usda, mirror_patch_across_plane, patch_unit_normal,
    sample_point_cloud, translate_curve, translate_patch,
};
pub use scene_types::{
    StudioAnimChannel, StudioCanvasPlane, StudioCheckpoint, StudioClipboardItem, StudioCurveRecord,
    StudioGroupNode, StudioProjectiveTexture, StudioSceneState, StudioShaderAsset,
    StudioSurfaceRecord,
};
pub use stage_workspace::{
    PdmVaultSession, SavedStudioSceneBlob, StagePromptKind, StageSetManifest, StageTab,
    StageWorkspaceState, StudioBridgeSession,
};
pub use visualization::{
    EnvironmentLightRig, MaterialProperties, StudioMaterialPreset, StudioShellState,
};

use std::fmt;

/// Error returned by Studio shell, display-layer, bookmark, and visualization operations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StudioError {
    EmptyName { kind: &'static str },
    DuplicateLayerName { name: String },
    LayerNotFound { id: u32 },
    CannotDeleteDefaultLayer,
    InvalidColor { rgba: String },
    BookmarkNotFound { name: String },
    InvalidCamera { reason: String },
    InvalidParameter { name: &'static str, detail: String },
    Serialization { detail: String },
}

impl fmt::Display for StudioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName { kind } => {
                write!(f, "{kind} name must not be empty or whitespace-only")
            }
            Self::DuplicateLayerName { name } => {
                write!(f, "display layer name '{name}' already exists")
            }
            Self::LayerNotFound { id } => write!(f, "display layer id {id} does not exist"),
            Self::CannotDeleteDefaultLayer => {
                write!(
                    f,
                    "cannot delete default display layer (id {DEFAULT_LAYER_ID})"
                )
            }
            Self::InvalidColor { rgba } => {
                write!(
                    f,
                    "invalid RGBA color {rgba}: expected finite values in [0.0, 1.0]"
                )
            }
            Self::BookmarkNotFound { name } => {
                write!(f, "camera bookmark '{name}' does not exist")
            }
            Self::InvalidCamera { reason } => write!(f, "invalid camera configuration: {reason}"),
            Self::InvalidParameter { name, detail } => {
                write!(f, "invalid studio parameter '{name}': {detail}")
            }
            Self::Serialization { detail } => write!(f, "studio JSON error: {detail}"),
        }
    }
}

impl std::error::Error for StudioError {}
