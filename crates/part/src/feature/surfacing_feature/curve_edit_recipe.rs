// SPDX-License-Identifier: GPL-2.0-only
//! The stored operation of a curve tool, with its options (#4250, #4405).
mod curve_reshape;

use super::{CurveSnapRecipe, KeypointForm, KeypointShape};
use crate::surfacing::{
    KnotSpacing, align_rebuild::CurveRefit, blend_curve::BlendBetweenCurvesOptions,
    curve_tools::reshape::CurveDivision,
};
use serde::{Deserialize, Serialize};

pub(super) use curve_reshape::refresh_reshaped_curve;
pub use curve_reshape::{CurveReshape, IsoLine};

/// Associative recompute recipe persisted alongside `SurfacingOperation::Curve3D` so
/// `resolve_with_snapshot` recomputes `blendCurve`, `rebuildCurve`, `fairCurve`,
/// `planarizeCurve`, and `sectionCurve` from live upstream parent geometry (#4250, #4254).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "op",
    content = "params",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum CurveEditRecipe {
    Blend {
        options: BlendBetweenCurvesOptions,
    },
    Rebuild {
        degree: usize,
        spans: usize,
    },
    /// The shape of the curve with other knots. A reference curve can be the second source.
    Refit {
        refit: CurveRefit,
    },
    Fair {
        smoothing_factor: f64,
        iterations: usize,
        lock_end_tangents: bool,
    },
    Planarize {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        plane_origin: Option<[f64; 3]>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        plane_normal: Option<[f64; 3]>,
        /// The nearest plane contains both ends of the curve. A given plane has no effect of it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        lock_ends: bool,
        /// The normal is a direction of the camera, not a principal axis.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        from_view: bool,
    },
    Section {
        plane_origin: [f64; 3],
        plane_normal: [f64; 3],
        degree: usize,
        samples: usize,
    },
    /// A parallel curve in the work plane of the feature, or on its surface.
    Offset {
        distance: f64,
        /// A bend with a smaller radius than the distance makes a loop, which the feature removes.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        cut_loops: bool,
    },
    /// The part of the first curve before or after its crossing with the second one.
    Trim {
        keep_end: bool,
    },
    /// The curve that has its two sources as views along the directions, or along their normals.
    Combine {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        directions: Option<[[f64; 3]; 2]>,
    },
    /// The line that touches both sources; the shortest one is number 1.
    TangentLine {
        solution: usize,
    },
    /// An arc that is tangent to two curves.
    Fillet {
        radius: f64,
        /// The feature also replaces both curves with their parts up to the arc.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        trim: bool,
        /// The section is a conic with this factor on its weight; no factor gives a circular arc.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        form_factor: Option<f64>,
        /// The normal that the plane of both curves must have; none takes the plane as it is.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        plane_normal: Option<[f64; 3]>,
    },
    /// A curve on a surface; no direction projects along the normals of the surface.
    Project {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        direction: Option<[f64; 3]>,
    },
    /// All projections of a curve on the current faces of a surface.
    ProjectOn {
        projection: super::CurveProjection,
    },
    /// Curves of degree 1 on meshes.
    OnMesh {
        tool: super::MeshCurveTool,
    },
    /// The same curve with another length, place, or end.
    Reshape {
        reshape: CurveReshape,
    },
    /// The parts of a curve between its cuts.
    Divide {
        division: CurveDivision,
    },
    Keypoint {
        shape: KeypointShape,
        /// None for the exact curve.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        form: Option<KeypointForm>,
    },
    /// A freeform cage with this number of faces along the length and the width of its source.
    FreeformGrid {
        faces: [usize; 2],
        /// The largest distance in cm from the source in each direction; the number of faces
        /// follows from it. A direction without it has its number in `faces`.
        #[serde(
            default,
            skip_serializing_if = "super::freeform_grid::has_no_deviation"
        )]
        deviation_cm: [Option<f64>; 2],
    },
    /// A freeform cage of a profile curve that turns about an axis.
    CageRevolve {
        revolve: super::CageRevolve,
    },
    /// The freeform cage of the source body with a thickness.
    CageThicken {
        thicken: super::CageThicken,
    },
    /// The freeform cage of the source body with new faces between two of its sides.
    CageBridge {
        bridge: super::CageBridge,
    },
    /// The freeform cage of the source body with other edges, faces, or vertices.
    CageEdit {
        edit: super::CageEdit,
    },
    /// The mirror image of the freeform cage of the source body.
    CageMirror {
        mirror: super::CageMirror,
    },
    Snapped {
        is_edit_point: bool,
        base_points: Vec<[f64; 3]>,
        degree: usize,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        weights: Option<Vec<f64>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        knots: Option<Vec<f64>>,
        spacing: KnotSpacing,
        #[serde(default)]
        progressive_degree: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        start_snap: Option<CurveSnapRecipe>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        end_snap: Option<CurveSnapRecipe>,
    },
}

impl CurveEditRecipe {
    /// Whether the recipe changes the control cage of its source body.
    pub(crate) const fn reads_cage(&self) -> bool {
        matches!(
            self,
            Self::CageThicken { .. }
                | Self::CageBridge { .. }
                | Self::CageEdit { .. }
                | Self::CageMirror { .. }
        )
    }
}
