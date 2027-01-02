// SPDX-License-Identifier: GPL-2.0-only
//! The mesh tools of a surfacing feature and their inputs.
use super::kinds::is_zero_f64;
use crate::surfacing::{
    NurbsCurve3D,
    mesh::{MeshBridge, MeshPosition, MeshRegion, SmoothLimits},
};
use serde::{Deserialize, Serialize};

fn is_false(value: &bool) -> bool {
    !*value
}

fn is_zero(value: &usize) -> bool {
    *value == 0
}

fn is_no_part(value: &u32) -> bool {
    *value == 0
}

/// Persisted mesh/fit surfacing options (`solid` body mode and explicit `fitSurface` UV counts).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MeshFeatureOptions {
    #[serde(default)]
    pub solid: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_spans: Option<[usize; 2]>,
}

/// Mesh processing / reverse-engineering tool kind stored on `SurfacingOperation::MeshSurface`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SurfacingMeshKind {
    NurbsToMesh,
    MeshSmooth,
    MeshReduce,
    MeshHoleFill,
    MeshOffset,
    FitNurbsFromMesh,
    MeshWeld,
    MeshStitch,
    MeshMerge,
    /// The normals of one shell, or of all shells, get the opposite direction.
    MeshReverse,
    /// The problems of the mesh go away, as far as a repair can do it.
    MeshRepair,
    /// A fill with a limit for the size of its triangles.
    MeshPatch,
    /// One of the two regions beside a curve on the mesh.
    MeshCut,
    /// The selected triangles, or the other ones.
    MeshSubset,
    /// A band of triangles between two border runs.
    MeshBridge,
    /// The mesh at its best place on another mesh.
    MeshPosition,
}

/// The [`MeshToolInputs::piece`] of a feature that keeps the two regions.
pub(crate) const BOTH_PIECES: usize = 2;

/// The inputs that only some mesh tools have.
///
/// # Example
/// ```ignore
/// let first_shell = MeshToolInputs { shell: Some(0), ..MeshToolInputs::default() };
/// ```
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MeshToolInputs {
    /// The shell that the tool changes; without it, the tool changes all of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shell: Option<usize>,
    /// The largest gap in cm that the tool closes.
    #[serde(default, skip_serializing_if = "is_zero_f64")]
    pub tolerance: f64,
    /// A repair only tells the problems.
    #[serde(default, skip_serializing_if = "is_false")]
    pub only_check: bool,
    /// A repair changes folded triangles too.
    #[serde(default, skip_serializing_if = "is_false")]
    pub unfolds: bool,
    /// A repair finds the triangles that go through each other.
    #[serde(default, skip_serializing_if = "is_false")]
    pub finds_crossings: bool,
    /// The curve of degree 1 on the mesh along which a cut goes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub curve: Option<NurbsCurve3D>,
    /// The direction in which a curve that is not on the mesh goes to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<[f64; 3]>,
    /// The region that a cut keeps: 0 on the left side of the curve, 1 for the rest, and
    /// [`BOTH_PIECES`] for two parts without a common side. A subset keeps the selected triangles
    /// for 0.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub piece: usize,
    /// The selected triangles of a subset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<MeshRegion>,
    /// The numbers of the borders that a patch fills; empty is all of them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub borders: Vec<usize>,
    /// What stays in a smoothing.
    #[serde(default, skip_serializing_if = "SmoothLimits::is_empty")]
    pub smooth: SmoothLimits,
    /// The part of the triangles that a reduction keeps, in percent; 0 is no such limit.
    #[serde(default, skip_serializing_if = "is_no_part")]
    pub percent: u32,
    /// The border runs that a bridge connects, with the numbers of the vertices of the source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bridge: Option<MeshBridge>,
    /// The other mesh to which the mesh goes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<MeshPosition>,
}

impl MeshToolInputs {
    /// Whether the tool has none of these inputs.
    pub(super) fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

impl SurfacingMeshKind {
    /// Default Model Browser feature name prefix for this mesh kind.
    pub fn default_feature_prefix(self) -> &'static str {
        match self {
            Self::NurbsToMesh => "NurbsToMesh",
            Self::MeshSmooth => "MeshSmooth",
            Self::MeshReduce => "MeshReduce",
            Self::MeshHoleFill => "MeshHoleFill",
            Self::MeshOffset => "MeshOffset",
            Self::MeshWeld => "MeshWeld",
            Self::MeshStitch => "MeshStitch",
            Self::MeshMerge => "MeshMerge",
            Self::MeshReverse => "MeshReverse",
            Self::MeshRepair => "MeshRepair",
            Self::MeshPatch => "MeshPatch",
            Self::MeshCut => "MeshCut",
            Self::MeshSubset => "MeshSubset",
            Self::MeshBridge => "MeshBridge",
            Self::MeshPosition => "MeshPosition",
            Self::FitNurbsFromMesh => "FitNurbsFromMesh",
        }
    }

    /// Model Browser display kind label for this mesh kind.
    pub fn browser_kind_name(self) -> &'static str {
        match self {
            Self::NurbsToMesh => "NURBS to Mesh",
            Self::MeshSmooth => "Mesh Smooth",
            Self::MeshReduce => "Mesh Reduce",
            Self::MeshHoleFill => "Mesh Hole Fill",
            Self::MeshOffset => "Mesh Offset",
            Self::MeshWeld => "Mesh Weld Vertices",
            Self::MeshStitch => "Mesh Stitch",
            Self::MeshMerge => "Mesh Merge",
            Self::MeshReverse => "Reverse Mesh Orientation",
            Self::MeshRepair => "Mesh Repair",
            Self::MeshPatch => "Mesh Patch",
            Self::MeshCut => "Mesh Cut",
            Self::MeshSubset => "Mesh Subset",
            Self::MeshBridge => "Mesh Bridge",
            Self::MeshPosition => "Mesh Positioning",
            Self::FitNurbsFromMesh => "Fit NURBS from Mesh",
        }
    }

    /// Whether the result takes the place of the source mesh.
    pub(super) fn is_in_place(self) -> bool {
        !matches!(self, Self::NurbsToMesh | Self::FitNurbsFromMesh)
    }
}
