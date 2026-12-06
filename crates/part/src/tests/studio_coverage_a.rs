// SPDX-License-Identifier: GPL-2.0-only
//! Behavioral unit tests covering Studio display controls, scene operations, layer workspace
//! operations, and workspace windows/listers/SBD/variants (Milestone M50).

use crate::surfacing::ConstructionPlaneAid;
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::locators::DeviationReport;
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch, primitive_plane, primitive_plane_with_options,
};
use crate::surfacing::studio::{
    DEFAULT_LAYER_ID, DisplayLayerManager, LayerPickState, LayerWorkspaceState, StudioAnimChannel,
    StudioCanvasEntry, StudioCheckpoint, StudioClipboardItem, StudioCurveRecord,
    StudioDisplayState, StudioError, StudioFloatingWindow, StudioGroupNode, StudioMaterialPreset,
    StudioObjectKind, StudioProjectiveTexture, StudioReferencedFile, StudioSbdNode,
    StudioSceneObject, StudioSceneState, StudioShaderAsset, StudioShelfItem, StudioShellState,
    StudioSurfaceRecord, StudioVariant, StudioViewportWindow, StudioWindowsState,
};
use std::collections::{BTreeMap, BTreeSet};

fn unit_patch() -> NurbsSurfacePatch {
    primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 5.0).expect("plane")
}

fn unit_curve() -> NurbsCurve3D {
    NurbsCurve3D::from_cvs(1, vec![[0.0; 3], [10.0, 0.0, 0.0]], None).expect("line")
}

mod cases_1;
mod cases_2;
mod cases_3;
