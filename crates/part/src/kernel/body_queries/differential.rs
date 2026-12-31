// SPDX-License-Identifier: GPL-2.0-only
//! Differential curve and surface evaluation: `body.edgeEvaluate` and `body.faceEvaluate`
//! `curvature` / `secondDerivatives` modes (G2, #4249).

use super::differential_helpers::{
    clamped_surface_bounds, coarse_curve_projection, eval_edge_mode, eval_face_diff_mode,
    golden_section_curve_projection,
};
use crate::kernel::NamedSolid;
use crate::{
    history::DocumentEditHistory,
    identity::DocumentGuid,
    vec3::{cross as cross3, dot as dot3},
};
use martensite_tkbrep::{
    brep::BRepTool,
    brep_adaptor::{BRepAdaptorCurve, BRepAdaptorSurface},
    topods::{self, Shape},
};
use martensite_tkg3d::{adaptor3d::Adaptor3dCurve, top_abs::Orientation};

/// Edge evaluation modes matching `Oblikovati.API` `wire.EdgeEval*`.
pub const EDGE_EVAL_POINT: &str = "point";
pub const EDGE_EVAL_TANGENT: &str = "tangent";
pub const EDGE_EVAL_SECOND_DERIVATIVE: &str = "secondDerivative";
pub const EDGE_EVAL_CURVATURE: &str = "curvature";
pub const EDGE_EVAL_CLOSEST_POINT: &str = "closestPoint";

/// Extended face evaluation modes matching `Oblikovati.API` `wire.FaceEval*`.
pub const FACE_EVAL_CURVATURE: &str = "curvature";
pub const FACE_EVAL_SECOND_DERIVATIVES: &str = "secondDerivatives";

/// Principal, Gaussian, and mean curvature at one `(u, v)` sample point on a face (1/cm, 1/cm²).
#[derive(Clone, Debug, PartialEq)]
pub struct FaceCurvatureSample {
    pub k1: f64,
    pub k2: f64,
    pub dir1: [f64; 3],
    pub dir2: [f64; 3],
    pub gaussian: f64,
    pub mean: f64,
}

/// Second partial derivatives `duu`, `duv`, `dvv` at one `(u, v)` sample point on a face.
#[derive(Clone, Debug, PartialEq)]
pub struct FaceSecondDerivativeSample {
    pub duu: [f64; 3],
    pub duv: [f64; 3],
    pub dvv: [f64; 3],
}

/// Extended face evaluation output for `curvature` and `secondDerivatives` modes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FaceDifferentialOutput {
    pub points: Option<Vec<f64>>,
    pub normals: Option<Vec<f64>>,
    pub u_tangents: Option<Vec<f64>>,
    pub v_tangents: Option<Vec<f64>>,
    pub curvature: Option<Vec<FaceCurvatureSample>>,
    pub second_derivatives: Option<Vec<FaceSecondDerivativeSample>>,
    pub param_range: Vec<f64>,
}

/// Result of `body.edgeEvaluate` matching `Oblikovati.API` `wire.BodyEdgeEvaluateResult`.
#[derive(Clone, Debug, PartialEq)]
pub struct BodyEdgeEvaluateOutput {
    pub points: Option<Vec<f64>>,
    pub tangents: Option<Vec<f64>>,
    pub second_derivatives: Option<Vec<f64>>,
    pub curvatures: Option<Vec<f64>>,
    pub curvature_normals: Option<Vec<f64>>,
    pub params: Option<Vec<f64>>,
    pub param_range: [f64; 2],
}

impl NamedSolid {
    /// Integrate the exact length in centimeters of the edge named by wire `edge_key`
    /// (`BRepGProp::linear_properties`, not a sampled polyline).
    ///
    /// Example: `let cm = body.body_edge_length_cm(history, document, &key)?;`
    pub(crate) fn body_edge_length_cm(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        edge_key: &str,
    ) -> Result<f64, String> {
        let edge = self.resolve_edge_by_wire_key(history, document, edge_key)?;
        crate::kernel::prism::named::analytic_edge_length(edge)
    }

    /// Batch-evaluate one edge's 3D curve (`point`, `tangent`, `secondDerivative`, `curvature`, `closestPoint`).
    pub fn body_edge_evaluate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        edge_key: &str,
        mode: &str,
        inputs: &[f64],
    ) -> Result<BodyEdgeEvaluateOutput, String> {
        let edge_shape = self.resolve_edge_by_wire_key(history, document, edge_key)?;
        let (curve, t0, t1) = edge_curve_and_range(edge_shape)?;
        let effective = match mode.trim() {
            "" => EDGE_EVAL_POINT,
            other => other,
        };
        let midpoint = [0.5 * (t0 + t1)];
        let param_inputs = if inputs.is_empty() { &midpoint } else { inputs };
        eval_edge_mode(&curve, effective, param_inputs, inputs, [t0, t1])
    }

    /// Evaluate `curvature` or `secondDerivatives` on one face addressed by its reference key.
    pub fn body_face_evaluate_differential(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face_key: &str,
        mode: &str,
        inputs: &[f64],
    ) -> Result<FaceDifferentialOutput, String> {
        let face_shape = self.resolve_face_by_wire_key(history, document, face_key)?;
        let face = topods::face(&face_shape).map_err(|cause| cause.to_string())?;
        let surf = BRepAdaptorSurface::with_face(&face, true).map_err(|cause| cause.to_string())?;
        let reversed = face_shape.orientation() == Orientation::Reversed;
        let bounds = clamped_surface_bounds(&surf)?;
        let midpoint = [0.5 * (bounds[0] + bounds[1]), 0.5 * (bounds[2] + bounds[3])];
        let param_inputs = if inputs.is_empty() { &midpoint } else { inputs };
        eval_face_diff_mode(&surf, reversed, mode, param_inputs, bounds)
    }
}

/// Compute scalar curvature `kappa` (1/cm) and unit principal normal from `(d1, d2)`.
pub fn curve_curvature_and_normal(d1: [f64; 3], d2: [f64; 3]) -> (f64, [f64; 3]) {
    let speed_sq = dot3(d1, d1);
    let speed = speed_sq.sqrt();
    if !speed.is_finite() || speed <= crate::tolerances::SINGULARITY_TOL {
        return (0.0, [0.0; 3]);
    }
    let c = cross3(d1, d2);
    let kappa = dot3(c, c).sqrt() / (speed_sq * speed);
    if !kappa.is_finite() || kappa <= crate::tolerances::SINGULARITY_TOL {
        return (0.0, [0.0; 3]);
    }
    let t_hat = [d1[0] / speed, d1[1] / speed, d1[2] / speed];
    let proj = dot3(d2, t_hat);
    let n_raw = [0, 1, 2].map(|i| d2[i] - proj * t_hat[i]);
    (kappa, normalize_or(n_raw, [0.0; 3]))
}

/// Compute principal, Gaussian, and mean curvatures + unit principal directions from surface D2.
pub fn compute_surface_curvature(
    du: [f64; 3],
    dv: [f64; 3],
    duu: [f64; 3],
    duv: [f64; 3],
    dvv: [f64; 3],
    normal: [f64; 3],
) -> FaceCurvatureSample {
    let (e, f, g) = (dot3(du, du), dot3(du, dv), dot3(dv, dv));
    let det1 = e * g - f * f;
    let frame = SurfaceFrame::new(du, dv, normal);
    if !det1.is_finite() || det1 <= crate::tolerances::SQUARED_SOLVER_TOL {
        return zero_curvature_sample(frame.fallback.0, frame.fallback.1);
    }
    let second = [dot3(duu, normal), dot3(duv, normal), dot3(dvv, normal)];
    shape_operator_curvature([e, f, g, det1], second, &frame)
}

struct SurfaceFrame {
    du: [f64; 3],
    dv: [f64; 3],
    normal: [f64; 3],
    fallback: ([f64; 3], [f64; 3]),
}

impl SurfaceFrame {
    fn new(du: [f64; 3], dv: [f64; 3], normal: [f64; 3]) -> Self {
        let dir1 = normalize_or(du, [1.0, 0.0, 0.0]);
        let dir2 = normalize_or(cross3(normal, dir1), [0.0, 1.0, 0.0]);
        Self {
            du,
            dv,
            normal,
            fallback: (dir1, dir2),
        }
    }
}

fn zero_curvature_sample(dir1: [f64; 3], dir2: [f64; 3]) -> FaceCurvatureSample {
    FaceCurvatureSample {
        k1: 0.0,
        k2: 0.0,
        dir1,
        dir2,
        gaussian: 0.0,
        mean: 0.0,
    }
}

fn shape_operator_matrix([e, f, g, det1]: [f64; 4], [l, m, n]: [f64; 3]) -> [[f64; 2]; 2] {
    [
        [(g * l - f * m) / det1, (g * m - f * n) / det1],
        [(-f * l + e * m) / det1, (-f * m + e * n) / det1],
    ]
}

fn shape_operator_curvature(
    first: [f64; 4],
    [l, m, n]: [f64; 3],
    frame: &SurfaceFrame,
) -> FaceCurvatureSample {
    let shape_op = shape_operator_matrix(first, [l, m, n]);
    let gaussian = (l * n - m * m) / first[3];
    let mean = 0.5 * (shape_op[0][0] + shape_op[1][1]);
    let disc = (mean * mean - gaussian).max(0.0).sqrt();
    let (k1, k2) = (mean + disc, mean - disc);
    let (dir1, dir2) = principal_directions(shape_op, k1, k2, frame);
    FaceCurvatureSample {
        k1,
        k2,
        dir1,
        dir2,
        gaussian,
        mean,
    }
}

fn principal_directions(
    shape_op: [[f64; 2]; 2],
    k1: f64,
    k2: f64,
    frame: &SurfaceFrame,
) -> ([f64; 3], [f64; 3]) {
    if (k1 - k2).abs() <= crate::tolerances::SOLVER_RELATIVE_TOL {
        frame.fallback
    } else {
        let d1 = principal_direction_3d(shape_op, k1, frame.du, frame.dv, frame.fallback.0);
        let d2 = normalize_or(cross3(frame.normal, d1), frame.fallback.1);
        (d1, d2)
    }
}

fn principal_direction_3d(
    shape_op: [[f64; 2]; 2],
    lambda: f64,
    du: [f64; 3],
    dv: [f64; 3],
    fallback: [f64; 3],
) -> [f64; 3] {
    let r1 = (shape_op[0][0] - lambda, shape_op[0][1]);
    let r2 = (shape_op[1][0], shape_op[1][1] - lambda);
    let (a, b) = if r1.0 * r1.0 + r1.1 * r1.1 >= r2.0 * r2.0 + r2.1 * r2.1 {
        (-r1.1, r1.0)
    } else {
        (-r2.1, r2.0)
    };
    normalize_or([0, 1, 2].map(|i| a * du[i] + b * dv[i]), fallback)
}

pub(crate) fn project_point_on_curve(
    curve: &BRepAdaptorCurve,
    target: [f64; 3],
    t0: f64,
    t1: f64,
) -> Result<(f64, [f64; 3]), String> {
    const SAMPLES: usize = 64;
    let best_t = coarse_curve_projection(curve, target, t0, t1, SAMPLES);
    let step = (t1 - t0) / SAMPLES as f64;
    let t = golden_section_curve_projection(
        curve,
        target,
        [(best_t - step).max(t0), (best_t + step).min(t1)],
    );
    let p = curve.value(t).map_err(|cause| cause.to_string())?;
    Ok((t, [p.x(), p.y(), p.z()]))
}

pub(super) fn edge_curve_and_range(
    edge_shape: &Shape,
) -> Result<(BRepAdaptorCurve, f64, f64), String> {
    let edge = topods::edge(edge_shape).map_err(|cause| cause.to_string())?;
    if BRepTool::degenerated(&edge).unwrap_or(false) {
        return Err("cannot evaluate a degenerated edge".into());
    }
    let curve = BRepAdaptorCurve::with_edge(&edge).map_err(|cause| cause.to_string())?;
    let t0 = curve.first_parameter().map_err(|cause| cause.to_string())?;
    let t1 = curve.last_parameter().map_err(|cause| cause.to_string())?;
    Ok((curve, t0, t1))
}

fn normalize_or(v: [f64; 3], fallback: [f64; 3]) -> [f64; 3] {
    let len = dot3(v, v).sqrt();
    if !len.is_finite() || len <= crate::tolerances::SINGULARITY_TOL {
        fallback
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}
