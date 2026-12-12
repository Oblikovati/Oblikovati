// SPDX-License-Identifier: GPL-2.0-only
//! Wire- and `.opd`-compatible B-Rep definition structs with explicit NURBS support (ADR-0044, #4246).

use serde::{Deserialize, Serialize};

fn is_false(value: &bool) -> bool {
    !*value
}

fn is_zero_i32(value: &i32) -> bool {
    *value == 0
}

fn is_zero_f64(value: &f64) -> bool {
    *value == 0.0
}

/// 3D control point `{ x, y, z }` in database units (cm).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BsplinePoint3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// 2D UV control point `{ x, y }`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BsplinePoint2 {
    pub x: f64,
    pub y: f64,
}

/// Explicit 3D NURBS curve recipe with expanded flat knot vector.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BsplineCurveModel {
    pub degree: i32,
    #[serde(default)]
    pub poles: Vec<BsplinePoint3>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weights: Option<Vec<f64>>,
    #[serde(default)]
    pub knots: Vec<f64>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub periodic: bool,
}

/// Explicit 2D UV NURBS curve recipe (pcurve / curve-on-surface).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BsplineCurve2dModel {
    pub degree: i32,
    #[serde(default)]
    pub poles: Vec<BsplinePoint2>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weights: Option<Vec<f64>>,
    #[serde(default)]
    pub knots: Vec<f64>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub periodic: bool,
}

/// Explicit NURBS surface recipe: poles in u-major order (`polesU * polesV`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BsplineSurfaceModel {
    pub degree_u: i32,
    pub degree_v: i32,
    pub poles_u: i32,
    pub poles_v: i32,
    #[serde(default)]
    pub poles: Vec<BsplinePoint3>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weights: Option<Vec<f64>>,
    #[serde(default)]
    pub knots_u: Vec<f64>,
    #[serde(default)]
    pub knots_v: Vec<f64>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub periodic_u: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub periodic_v: bool,
}

/// Edge model-space curve definition tagged by `kind` (`lineSegment`, `arc`, `polyline`, `bspline`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrepCurveModel {
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub points: Option<Vec<f64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub center: Option<Vec<f64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub normal: Option<Vec<f64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ref_dir: Option<Vec<f64>>,
    #[serde(default, skip_serializing_if = "is_zero_f64")]
    pub radius: f64,
    #[serde(default, skip_serializing_if = "is_zero_f64")]
    pub start_angle: f64,
    #[serde(default, skip_serializing_if = "is_zero_f64")]
    pub sweep_angle: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bspline: Option<BsplineCurveModel>,
}

/// Face surface definition tagged by `kind` (`plane`, `cylinder`, `cone`, `sphere`, `torus`, `bspline`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrepSurfaceModel {
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<Vec<f64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub normal: Option<Vec<f64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub axis: Option<Vec<f64>>,
    #[serde(default, skip_serializing_if = "is_zero_f64")]
    pub radius: f64,
    #[serde(default, skip_serializing_if = "is_zero_f64")]
    pub half_angle: f64,
    #[serde(default, skip_serializing_if = "is_zero_f64")]
    pub major_radius: f64,
    #[serde(default, skip_serializing_if = "is_zero_f64")]
    pub minor_radius: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bspline: Option<BsplineSurfaceModel>,
}

/// Definition-graph vertex in database units (cm).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrepVertexModel {
    #[serde(default)]
    pub position: Vec<f64>,
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub associative_id: i32,
}

/// Definition-graph edge: curve plus endpoint vertex indices.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrepEdgeModel {
    pub curve: BrepCurveModel,
    pub start_vertex: i32,
    pub end_vertex: i32,
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub associative_id: i32,
}

/// Oriented edge use within a boundary loop, with optional 2D UV pcurve.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrepEdgeUseModel {
    pub edge: i32,
    #[serde(default, skip_serializing_if = "is_false")]
    pub opposed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pcurve: Option<BsplineCurve2dModel>,
}

/// Boundary loop of edge uses; a face's first loop is its outer boundary.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrepLoopModel {
    #[serde(default)]
    pub uses: Vec<BrepEdgeUseModel>,
}

/// Face definition: surface, optional loops (empty allowed for untrimmed NURBS), open COS, and sense.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrepFaceModel {
    pub surface: BrepSurfaceModel,
    #[serde(default, skip_serializing_if = "is_false")]
    pub param_reversed: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub loops: Vec<BrepLoopModel>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        rename = "curvesOnSurface"
    )]
    pub curves_on_surface: Vec<BsplineCurve2dModel>,
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub associative_id: i32,
}

/// Shell grouping face indices.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrepShellModel {
    #[serde(default)]
    pub faces: Vec<i32>,
}

/// Free wire grouping edge indices.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrepWireModel {
    #[serde(default)]
    pub edges: Vec<i32>,
}

/// Connected region grouping shells and free wires.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrepLumpModel {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shells: Vec<BrepShellModel>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wires: Vec<BrepWireModel>,
}

/// Bottom-up B-Rep body definition graph supporting analytic and explicit NURBS geometry.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrepBodyModel {
    #[serde(default, skip_serializing_if = "is_false")]
    pub solid: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub vertices: Vec<BrepVertexModel>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edges: Vec<BrepEdgeModel>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub faces: Vec<BrepFaceModel>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lumps: Vec<BrepLumpModel>,
}

fn convert_bspline_curve(src: &oblikovati_api::types::BSplineCurveDef) -> BsplineCurveModel {
    BsplineCurveModel {
        degree: src.degree as i32,
        poles: src
            .poles
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .map(|p| BsplinePoint3 {
                x: p.x,
                y: p.y,
                z: p.z,
            })
            .collect(),
        weights: src.weights.clone(),
        knots: src.knots.clone().unwrap_or_default(),
        periodic: src.periodic,
    }
}

fn convert_bspline_curve_2d(src: &oblikovati_api::types::BSplineCurve2dDef) -> BsplineCurve2dModel {
    BsplineCurve2dModel {
        degree: src.degree as i32,
        poles: src
            .poles
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .map(|p| BsplinePoint2 { x: p.x, y: p.y })
            .collect(),
        weights: src.weights.clone(),
        knots: src.knots.clone().unwrap_or_default(),
        periodic: src.periodic,
    }
}

fn convert_bspline_surface(src: &oblikovati_api::types::BSplineSurfaceDef) -> BsplineSurfaceModel {
    BsplineSurfaceModel {
        degree_u: src.degree_u as i32,
        degree_v: src.degree_v as i32,
        poles_u: src.poles_u as i32,
        poles_v: src.poles_v as i32,
        poles: src
            .poles
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .map(|p| BsplinePoint3 {
                x: p.x,
                y: p.y,
                z: p.z,
            })
            .collect(),
        weights: src.weights.clone(),
        knots_u: src.knots_u.clone().unwrap_or_default(),
        knots_v: src.knots_v.clone().unwrap_or_default(),
        periodic_u: src.periodic_u,
        periodic_v: src.periodic_v,
    }
}

fn convert_vertex(v: &oblikovati_api::types::BrepVertexDef) -> BrepVertexModel {
    BrepVertexModel {
        position: v.position.clone().unwrap_or_default(),
        associative_id: v.associative_id as i32,
    }
}

fn convert_edge(e: &oblikovati_api::types::BrepEdgeDef) -> BrepEdgeModel {
    BrepEdgeModel {
        curve: BrepCurveModel {
            kind: e.curve.kind.clone(),
            points: e.curve.points.clone(),
            center: e.curve.center.clone(),
            normal: e.curve.normal.clone(),
            ref_dir: e.curve.ref_dir.clone(),
            radius: e.curve.radius,
            start_angle: e.curve.start_angle,
            sweep_angle: e.curve.sweep_angle,
            bspline: e.curve.b_spline.as_deref().map(convert_bspline_curve),
        },
        start_vertex: e.start_vertex as i32,
        end_vertex: e.end_vertex as i32,
        associative_id: e.associative_id as i32,
    }
}

fn convert_loop(lp: &oblikovati_api::types::BrepLoopDef) -> BrepLoopModel {
    BrepLoopModel {
        uses: lp
            .uses
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .map(|u| BrepEdgeUseModel {
                edge: u.edge as i32,
                opposed: u.opposed,
                pcurve: u.p_curve.as_deref().map(convert_bspline_curve_2d),
            })
            .collect(),
    }
}

fn convert_face(f: &oblikovati_api::types::BrepFaceDef) -> BrepFaceModel {
    BrepFaceModel {
        surface: BrepSurfaceModel {
            kind: f.surface.kind.clone(),
            origin: f.surface.origin.clone(),
            normal: f.surface.normal.clone(),
            axis: f.surface.axis.clone(),
            radius: f.surface.radius,
            half_angle: f.surface.half_angle,
            major_radius: f.surface.major_radius,
            minor_radius: f.surface.minor_radius,
            bspline: f.surface.b_spline.as_deref().map(convert_bspline_surface),
        },
        param_reversed: f.param_reversed,
        loops: f
            .loops
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .map(convert_loop)
            .collect(),
        curves_on_surface: f
            .curves_on_surface
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .map(convert_bspline_curve_2d)
            .collect(),
        associative_id: f.associative_id as i32,
    }
}

fn convert_lump(lump: &oblikovati_api::types::BrepLumpDef) -> BrepLumpModel {
    let shells = lump
        .shells
        .as_deref()
        .unwrap_or(&[])
        .iter()
        .map(|sh| BrepShellModel {
            faces: sh
                .faces
                .as_deref()
                .unwrap_or(&[])
                .iter()
                .map(|&i| i as i32)
                .collect(),
        })
        .collect();
    let wires = lump
        .wires
        .as_deref()
        .unwrap_or(&[])
        .iter()
        .map(|w| BrepWireModel {
            edges: w
                .edges
                .as_deref()
                .unwrap_or(&[])
                .iter()
                .map(|&i| i as i32)
                .collect(),
        })
        .collect();
    BrepLumpModel { shells, wires }
}

impl From<&oblikovati_api::types::BrepBodyDefinition> for BrepBodyModel {
    fn from(src: &oblikovati_api::types::BrepBodyDefinition) -> Self {
        Self {
            solid: src.solid,
            vertices: src
                .vertices
                .as_deref()
                .unwrap_or(&[])
                .iter()
                .map(convert_vertex)
                .collect(),
            edges: src
                .edges
                .as_deref()
                .unwrap_or(&[])
                .iter()
                .map(convert_edge)
                .collect(),
            faces: src
                .faces
                .as_deref()
                .unwrap_or(&[])
                .iter()
                .map(convert_face)
                .collect(),
            lumps: src
                .lumps
                .as_deref()
                .unwrap_or(&[])
                .iter()
                .map(convert_lump)
                .collect(),
        }
    }
}
