// SPDX-License-Identifier: GPL-2.0-only
//! Behavioral unit tests covering Studio lighting/shaders, stage workspace/PDM/bridges,
//! surfacing pick engine, animation/expressions/motion-path, and camera bookmarks/turntable (M50).

use crate::named_view::{NamedViewCamera, NamedViews};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::primary_surfaces::primitive_plane;
use crate::surfacing::studio::{
    ALL_TRANSFORM_CHANNELS, BookmarkManager, CameraBookmark, DisplayLayerManager,
    EnvironmentLightRig, LayerPickState, PdmVaultSession, StagePromptKind, StageSetManifest,
    StageWorkspaceState, StudioAnimationState, StudioBridgeSession, StudioError, StudioLightKind,
    StudioMaterialPreset, StudioSceneLight, StudioSceneShader, StudioShadingModel,
    StudioShellState, StudioVisualizationState, SurfacingObjectKind, SurfacingPickEngine,
    SurfacingSceneObject, TurntableAnimationSpec, grow_cv_selection, interpolate_named_views,
    pick_curve_chain, shrink_cv_selection,
};
use crate::vec3;
use oblikovati_api::types::{ORTHOGRAPHIC_PROJECTION, PERSPECTIVE_PROJECTION};
use std::collections::BTreeSet;

fn line_curve(a: [f64; 3], b: [f64; 3]) -> NurbsCurve3D {
    NurbsCurve3D::from_cvs(1, vec![a, b], None).expect("line curve")
}

mod cases_1;
mod cases_2;
