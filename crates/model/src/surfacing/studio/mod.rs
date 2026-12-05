// SPDX-License-Identifier: GPL-2.0-only
//! Studio shell state, Alias-style display layers, camera bookmarks, turntable
//! animation, material presets, and environment lighting rigs (Milestone M49 P4, #4260).

pub mod animation;
pub mod camera;
pub mod display;
pub mod layer_ops;
pub mod layers;
pub mod preferences;
pub mod scene_export;
pub mod scene_lighting;
pub mod scene_ops;
pub mod scene_pick;
pub mod scene_types;
pub mod stage_workspace;
pub mod utilities;
pub mod viewport_nav;
pub mod visualization;
pub mod workspace;
pub mod workspace_windows;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod workspace_tests;

pub use animation::{ALL_TRANSFORM_CHANNELS, StudioAnimationState};
pub use camera::{
    BookmarkManager, CameraBookmark, TurntableAnimationSpec, interpolate_named_views,
};
pub use display::{
    StudioDisplayState, StudioObjectKind, StudioSceneObject, StudioViewportWindow,
};
pub use layer_ops::{LayerAssignUndoRecord, LayerFolder, LayerWorkspaceState};
pub use layers::{
    DEFAULT_LAYER_ID, DEFAULT_LAYER_NAME, DisplayLayer, DisplayLayerManager, LayerPickState,
};
pub use preferences::{StudioPreferenceSet, StudioPreferencesState};
pub use scene_export::{
    RapidPrototypeExportResult, SlcExportResult, StudioExportDialogOptions, SvgExportResult,
    export_curve_to_svg_beziers, export_mesh_rapid_prototype, export_mesh_slc,
    export_subd_cage_usda, import_subd_cage_usda, mirror_patch_across_plane, patch_unit_normal,
    sample_point_cloud, translate_curve, translate_patch,
};
pub use scene_lighting::{
    StudioLightKind, StudioSceneLight, StudioSceneShader, StudioShadingModel,
    StudioVisualizationState,
};
pub use scene_pick::{
    SurfacingObjectKind, SurfacingPickEngine, SurfacingSceneObject, grow_cv_selection,
    pick_curve_chain, shrink_cv_selection,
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
pub use utilities::{
    StudioAddonEntry, StudioGpuAdapterInfo, StudioLogSeverity, StudioPluginEntry,
    StudioUtilitiesState,
};
pub use viewport_nav::{
    GridPreset, MIN_DOLLY_DISTANCE_MM, MIN_NEAR_CLIP_MM, StudioCameraController,
    ViewportDisplaySettings, rotate_around_axis,
};
pub use visualization::{
    EnvironmentLightRig, MaterialProperties, StudioMaterialPreset, StudioShellState,
};
pub use workspace::StudioWorkspaceState;
pub use workspace_windows::{
    StudioCanvasEntry, StudioFloatingWindow, StudioReferencedFile, StudioSbdNode, StudioShelfItem,
    StudioVariant, StudioWindowsState,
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
