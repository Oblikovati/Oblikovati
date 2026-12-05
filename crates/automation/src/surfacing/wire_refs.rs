// SPDX-License-Identifier: GPL-2.0-only
//! Wire reference shorthand types (accepting either structured `SurfacingGeometryRef` or
//! plain feature/plane names) and `Curve3D` wire arguments (CAR-05, CAR-06; #4250, #4252).

use oblikovati_model::{
    feature::surfacing_feature::SurfacingGeometryRef,
    surfacing::{
        ContinuityOrder, NurbsCurve3D,
        fillets_blends::{FlangeDirection, SurfaceEdgeSide},
        primary_surfaces::NurbsSurfacePatch,
    },
};
use serde::Deserialize;

/// Surface body/face reference in JSON/Lua: accepts either a structured `SurfacingGeometryRef`
/// (`{"kind":"surfaceBody","feature":"Skin1"}`) or a plain feature name string (`"Skin1"`).
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub(super) enum WireSurfaceRef {
    Typed(SurfacingGeometryRef),
    Name(String),
}

impl WireSurfaceRef {
    pub(super) fn into_geometry_ref(self) -> SurfacingGeometryRef {
        match self {
            Self::Typed(r) => r,
            Self::Name(feature) => SurfacingGeometryRef::SurfaceBody {
                feature,
                face_index: 0,
            },
        }
    }
}

/// Curve reference in JSON/Lua: accepts either a structured `SurfacingGeometryRef`
/// (`{"kind":"modelEdge","feature":"Curve1"}` / `{"kind":"sketchCurve","sketch":"Sketch1"}`)
/// or a plain feature name string (`"Curve1"`).
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub(super) enum WireCurveRef {
    Typed(SurfacingGeometryRef),
    Name(String),
}

impl WireCurveRef {
    pub(super) fn into_geometry_ref(self) -> SurfacingGeometryRef {
        match self {
            Self::Typed(r) => r,
            Self::Name(feature) => SurfacingGeometryRef::ModelEdge {
                feature,
                edge_index: 0,
            },
        }
    }
}

/// Work plane reference in JSON/Lua: accepts either a structured `SurfacingGeometryRef`
/// (`{"kind":"workPlane","plane":"XY Plane"}`) or a plain plane name string (`"XY Plane"`).
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub(super) enum WireWorkPlaneRef {
    Typed(SurfacingGeometryRef),
    Name(String),
}

impl WireWorkPlaneRef {
    pub(super) fn into_geometry_ref(self) -> SurfacingGeometryRef {
        match self {
            Self::Typed(r) => r,
            Self::Name(plane) => SurfacingGeometryRef::WorkPlane { plane },
        }
    }
}

pub(super) fn into_surface_refs(refs: Vec<WireSurfaceRef>) -> Vec<SurfacingGeometryRef> {
    refs.into_iter()
        .map(WireSurfaceRef::into_geometry_ref)
        .collect()
}

pub(super) fn into_curve_refs(
    sketch_curve_refs: Vec<WireCurveRef>,
    curve_refs: Vec<WireCurveRef>,
) -> Vec<SurfacingGeometryRef> {
    sketch_curve_refs
        .into_iter()
        .chain(curve_refs)
        .map(WireCurveRef::into_geometry_ref)
        .collect()
}

/// Wire arguments for first-class `curve3d` / `cvCurve` / `editPointCurve` / `sectionCurve`
/// `features.add` calls (CAR-06; #4250).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireCurve3dArgs {
    #[serde(default)]
    pub mode: Option<String>,
    #[serde(default)]
    pub curve: Option<NurbsCurve3D>,
    #[serde(default)]
    pub control_points: Vec<[f64; 3]>,
    #[serde(default)]
    pub cvs: Vec<[f64; 3]>,
    #[serde(default)]
    pub points: Vec<[f64; 3]>,
    #[serde(default)]
    pub edit_points: Vec<[f64; 3]>,
    #[serde(default)]
    pub degree: Option<usize>,
    #[serde(default)]
    pub weights: Option<Vec<f64>>,
    #[serde(default)]
    pub knots: Option<Vec<f64>>,
    #[serde(default)]
    pub base_surface: Option<NurbsSurfacePatch>,
    #[serde(default)]
    pub body_refs: Vec<WireSurfaceRef>,
    #[serde(default)]
    pub face_refs: Vec<WireSurfaceRef>,
    #[serde(default)]
    pub plane_origin: Option<[f64; 3]>,
    #[serde(default)]
    pub plane_normal: Option<[f64; 3]>,
    #[serde(default)]
    pub work_plane_ref: Option<WireWorkPlaneRef>,
    #[serde(default)]
    pub samples: Option<usize>,
    #[serde(default)]
    pub name: Option<String>,
}

/// Closed planar boundary input for `setPlanar`: accepts a full `NurbsCurve3D` object,
/// an inline closed 3D point loop `[[x, y, z], ...]`, or a curve reference / feature-name string.
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub(super) enum WirePlanarBoundary {
    Curve(NurbsCurve3D),
    Points(Vec<[f64; 3]>),
    Ref(WireCurveRef),
}

/// Reference pull direction for `flange`: accepts a `FlangeDirection` (`"surfaceNormal"` or
/// `{"pullDirection": [dx, dy, dz]}`) or a plain 3D vector `[dx, dy, dz]`.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(untagged)]
pub(super) enum WireFlangeDirection {
    Typed(FlangeDirection),
    Vector([f64; 3]),
}

impl WireFlangeDirection {
    pub(super) fn into_flange_direction(self) -> FlangeDirection {
        match self {
            Self::Typed(d) => d,
            Self::Vector(v) => FlangeDirection::PullDirection(v),
        }
    }
}

/// Partial or complete `spec` object for `freeformBlend` allowing `surfaceA`/`surfaceB`
/// to be omitted when supplied via top-level `bodyRefs`/`faceRefs` or `surfaceA`/`surfaceB`.
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireFreeformBlendSpec {
    #[serde(default)]
    pub surface_a: Option<NurbsSurfacePatch>,
    #[serde(default)]
    pub edge_a: Option<SurfaceEdgeSide>,
    #[serde(default)]
    pub surface_b: Option<NurbsSurfacePatch>,
    #[serde(default)]
    pub edge_b: Option<SurfaceEdgeSide>,
    #[serde(default)]
    pub continuity: Option<ContinuityOrder>,
    #[serde(default)]
    pub continuity_a: Option<ContinuityOrder>,
    #[serde(default)]
    pub continuity_b: Option<ContinuityOrder>,
    #[serde(default)]
    pub scale_a: Option<f64>,
    #[serde(default)]
    pub scale_b: Option<f64>,
    #[serde(default)]
    pub crown: Option<f64>,
    #[serde(default)]
    pub flip_edge_b: Option<bool>,
}

/// Partial or complete `spec` object for `flange` allowing `baseSurface` (and optional fields)
/// to be omitted when supplied via top-level `bodyRefs`/`faceRefs` or `baseSurface`.
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireFlangeSpec {
    #[serde(default)]
    pub base_surface: Option<NurbsSurfacePatch>,
    #[serde(default)]
    pub edge: Option<SurfaceEdgeSide>,
    #[serde(default)]
    pub direction: Option<WireFlangeDirection>,
    #[serde(default)]
    pub pull_direction: Option<[f64; 3]>,
    #[serde(default)]
    pub draft_angle_deg: Option<f64>,
    #[serde(default)]
    pub angle_deg: Option<f64>,
    #[serde(default)]
    pub draft_angle: Option<f64>,
    #[serde(default)]
    pub length: Option<f64>,
    #[serde(default)]
    pub height: Option<f64>,
    #[serde(default)]
    pub crown: Option<f64>,
    #[serde(default)]
    pub flip: Option<bool>,
}

/// Wire arguments for `freeformBlend` supporting full/partial `spec` and top-level
/// `bodyRefs`/`faceRefs` or inline `surfaceA`/`surfaceB` (Gap 26, #4252).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireFreeformBlendArgs {
    #[serde(default)]
    pub spec: Option<WireFreeformBlendSpec>,
    #[serde(default)]
    pub surface_a: Option<NurbsSurfacePatch>,
    #[serde(default)]
    pub surface_b: Option<NurbsSurfacePatch>,
    #[serde(default)]
    pub body_refs: Vec<WireSurfaceRef>,
    #[serde(default)]
    pub face_refs: Vec<WireSurfaceRef>,
    #[serde(default)]
    pub edge_a: Option<SurfaceEdgeSide>,
    #[serde(default)]
    pub edge_b: Option<SurfaceEdgeSide>,
    #[serde(default)]
    pub continuity: Option<ContinuityOrder>,
    #[serde(default)]
    pub continuity_a: Option<ContinuityOrder>,
    #[serde(default)]
    pub continuity_b: Option<ContinuityOrder>,
    #[serde(default)]
    pub scale_a: Option<f64>,
    #[serde(default)]
    pub scale_b: Option<f64>,
    #[serde(default)]
    pub crown: Option<f64>,
    #[serde(default)]
    pub flip_edge_b: Option<bool>,
    #[serde(default)]
    pub name: Option<String>,
}

/// Wire arguments for `flange` supporting full/partial `spec` and top-level
/// `bodyRefs`/`faceRefs` or inline `baseSurface` with intuitive Lua-friendly defaults
/// (Gaps 26–27, #4252).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireFlangeArgs {
    #[serde(default)]
    pub spec: Option<WireFlangeSpec>,
    #[serde(default)]
    pub base_surface: Option<NurbsSurfacePatch>,
    #[serde(default)]
    pub body_refs: Vec<WireSurfaceRef>,
    #[serde(default)]
    pub face_refs: Vec<WireSurfaceRef>,
    #[serde(default)]
    pub edge: Option<SurfaceEdgeSide>,
    #[serde(default)]
    pub direction: Option<WireFlangeDirection>,
    #[serde(default)]
    pub pull_direction: Option<[f64; 3]>,
    #[serde(default)]
    pub draft_angle_deg: Option<f64>,
    #[serde(default)]
    pub angle_deg: Option<f64>,
    #[serde(default)]
    pub draft_angle: Option<f64>,
    #[serde(default)]
    pub length: Option<f64>,
    #[serde(default)]
    pub height: Option<f64>,
    #[serde(default)]
    pub crown: Option<f64>,
    #[serde(default)]
    pub radius: Option<f64>,
    #[serde(default)]
    pub flip: Option<bool>,
    #[serde(default)]
    pub name: Option<String>,
}
