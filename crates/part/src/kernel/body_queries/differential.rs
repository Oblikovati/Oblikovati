// SPDX-License-Identifier: GPL-2.0-only
//! Differential curve and surface evaluation: `body.edgeEvaluate` and `body.faceEvaluate`
//! `curvature` / `secondDerivatives` modes (G2, #4249).

use super::require_finite_point;
use crate::kernel::NamedSolid;
use crate::{
    history::DocumentEditHistory,
    identity::DocumentGuid,
    vec3::{cross as cross3, dot as dot3},
};
use martensite_tkbrep::{
    brep::BRepTool,
    brep_adaptor::{BRepAdaptorCurve, BRepAdaptorSurface},
    topods,
};
use martensite_tkg3d::{
    adaptor3d::{Adaptor3dCurve, Adaptor3dSurface},
    top_abs::Orientation,
};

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

const DOMAIN_CLAMP: f64 = 1e6;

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
        let edge = topods::edge(edge_shape).map_err(|cause| cause.to_string())?;
        if BRepTool::degenerated(&edge).unwrap_or(false) {
            return Err("cannot evaluate a degenerated edge".into());
        }
        let curve = BRepAdaptorCurve::with_edge(&edge).map_err(|cause| cause.to_string())?;
        let t0 = curve.first_parameter().map_err(|cause| cause.to_string())?;
        let t1 = curve.last_parameter().map_err(|cause| cause.to_string())?;
        let effective = if mode.trim().is_empty() {
            EDGE_EVAL_POINT
        } else {
            mode.trim()
        };
        let midpoint = [0.5 * (t0 + t1)];
        let param_inputs = if inputs.is_empty() { &midpoint } else { inputs };

        let mut points = Vec::new();
        let mut tangents = Vec::new();
        let mut second_derivatives = Vec::new();
        let mut curvatures = Vec::new();
        let mut curvature_normals = Vec::new();
        let mut params = Vec::new();

        match effective {
            EDGE_EVAL_POINT => {
                for &t in param_inputs {
                    require_finite_scalar(t, "parameter")?;
                    let p = curve
                        .value(t)
                        .map_err(|cause| format!("edgeEvaluate point: {cause}"))?;
                    points.extend_from_slice(&[p.x(), p.y(), p.z()]);
                }
            }
            EDGE_EVAL_TANGENT => {
                for &t in param_inputs {
                    require_finite_scalar(t, "parameter")?;
                    let (p, d1) = curve
                        .d1(t)
                        .map_err(|cause| format!("edgeEvaluate tangent: {cause}"))?;
                    points.extend_from_slice(&[p.x(), p.y(), p.z()]);
                    tangents.extend_from_slice(&[d1.x(), d1.y(), d1.z()]);
                }
            }
            EDGE_EVAL_SECOND_DERIVATIVE => {
                for &t in param_inputs {
                    require_finite_scalar(t, "parameter")?;
                    let (p, d1, d2) = curve
                        .d2(t)
                        .map_err(|cause| format!("edgeEvaluate secondDerivative: {cause}"))?;
                    points.extend_from_slice(&[p.x(), p.y(), p.z()]);
                    tangents.extend_from_slice(&[d1.x(), d1.y(), d1.z()]);
                    second_derivatives.extend_from_slice(&[d2.x(), d2.y(), d2.z()]);
                }
            }
            EDGE_EVAL_CURVATURE => {
                for &t in param_inputs {
                    require_finite_scalar(t, "parameter")?;
                    let (p, d1, d2) = curve
                        .d2(t)
                        .map_err(|cause| format!("edgeEvaluate curvature: {cause}"))?;
                    let t_vec = [d1.x(), d1.y(), d1.z()];
                    let d2_vec = [d2.x(), d2.y(), d2.z()];
                    let (kappa, normal) = curve_curvature_and_normal(t_vec, d2_vec);
                    points.extend_from_slice(&[p.x(), p.y(), p.z()]);
                    tangents.extend_from_slice(&t_vec);
                    curvatures.push(kappa);
                    curvature_normals.extend_from_slice(&normal);
                }
            }
            EDGE_EVAL_CLOSEST_POINT => {
                for &target in inputs.as_chunks::<3>().0 {
                    require_finite_point(target, "input point")?;
                    let (t, pt) = project_point_on_curve(&curve, target, t0, t1)?;
                    points.extend_from_slice(&pt);
                    params.push(t);
                }
            }
            other => {
                return Err(format!(
                    "unknown edge-evaluate mode {other:?} (want {EDGE_EVAL_POINT:?}, \
                     {EDGE_EVAL_TANGENT:?}, {EDGE_EVAL_SECOND_DERIVATIVE:?}, \
                     {EDGE_EVAL_CURVATURE:?} or {EDGE_EVAL_CLOSEST_POINT:?})"
                ));
            }
        }

        Ok(BodyEdgeEvaluateOutput {
            points: (!points.is_empty()).then_some(points),
            tangents: (!tangents.is_empty()).then_some(tangents),
            second_derivatives: (!second_derivatives.is_empty()).then_some(second_derivatives),
            curvatures: (!curvatures.is_empty()).then_some(curvatures),
            curvature_normals: (!curvature_normals.is_empty()).then_some(curvature_normals),
            params: (!params.is_empty()).then_some(params),
            param_range: [t0, t1],
        })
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
        let u_min = clamp_domain(surf.first_u_parameter().map_err(|c| c.to_string())?);
        let u_max = clamp_domain(surf.last_u_parameter().map_err(|c| c.to_string())?);
        let v_min = clamp_domain(surf.first_v_parameter().map_err(|c| c.to_string())?);
        let v_max = clamp_domain(surf.last_v_parameter().map_err(|c| c.to_string())?);

        let midpoint = [0.5 * (u_min + u_max), 0.5 * (v_min + v_max)];
        let param_inputs = if inputs.is_empty() { &midpoint } else { inputs };

        let mut points = Vec::new();
        let mut normals = Vec::new();
        let mut u_tangents = Vec::new();
        let mut v_tangents = Vec::new();
        let mut curvature = Vec::new();
        let mut second_derivatives = Vec::new();

        match mode {
            FACE_EVAL_CURVATURE => {
                for pair in param_inputs.as_chunks::<2>().0 {
                    let d2 = surf
                        .d2(pair[0], pair[1])
                        .map_err(|cause| format!("faceEvaluate curvature: {cause}"))?;
                    let du = [d2.d1u.x(), d2.d1u.y(), d2.d1u.z()];
                    let dv = [d2.d1v.x(), d2.d1v.y(), d2.d1v.z()];
                    let duu = [d2.d2u.x(), d2.d2u.y(), d2.d2u.z()];
                    let duv = [d2.d2uv.x(), d2.d2uv.y(), d2.d2uv.z()];
                    let dvv = [d2.d2v.x(), d2.d2v.y(), d2.d2v.z()];
                    let normal = oriented_unit_normal(du, dv, reversed);
                    let sample = compute_surface_curvature(du, dv, duu, duv, dvv, normal);
                    points.extend_from_slice(&[d2.point.x(), d2.point.y(), d2.point.z()]);
                    normals.extend_from_slice(&normal);
                    curvature.push(sample);
                }
            }
            FACE_EVAL_SECOND_DERIVATIVES => {
                for pair in param_inputs.as_chunks::<2>().0 {
                    let d2 = surf
                        .d2(pair[0], pair[1])
                        .map_err(|cause| format!("faceEvaluate secondDerivatives: {cause}"))?;
                    points.extend_from_slice(&[d2.point.x(), d2.point.y(), d2.point.z()]);
                    u_tangents.extend_from_slice(&[d2.d1u.x(), d2.d1u.y(), d2.d1u.z()]);
                    v_tangents.extend_from_slice(&[d2.d1v.x(), d2.d1v.y(), d2.d1v.z()]);
                    second_derivatives.push(FaceSecondDerivativeSample {
                        duu: [d2.d2u.x(), d2.d2u.y(), d2.d2u.z()],
                        duv: [d2.d2uv.x(), d2.d2uv.y(), d2.d2uv.z()],
                        dvv: [d2.d2v.x(), d2.d2v.y(), d2.d2v.z()],
                    });
                }
            }
            other => {
                return Err(format!(
                    "unknown differential face-evaluate mode {other:?} (want {FACE_EVAL_CURVATURE:?} or {FACE_EVAL_SECOND_DERIVATIVES:?})"
                ));
            }
        }

        Ok(FaceDifferentialOutput {
            points: (!points.is_empty()).then_some(points),
            normals: (!normals.is_empty()).then_some(normals),
            u_tangents: (!u_tangents.is_empty()).then_some(u_tangents),
            v_tangents: (!v_tangents.is_empty()).then_some(v_tangents),
            curvature: (!curvature.is_empty()).then_some(curvature),
            second_derivatives: (!second_derivatives.is_empty()).then_some(second_derivatives),
            param_range: vec![u_min, v_min, u_max, v_max],
        })
    }
}

/// Compute scalar curvature `kappa` (1/cm) and unit principal normal from `(d1, d2)`.
pub fn curve_curvature_and_normal(d1: [f64; 3], d2: [f64; 3]) -> (f64, [f64; 3]) {
    let speed_sq = dot3(d1, d1);
    let speed = speed_sq.sqrt();
    if !speed.is_finite() || speed <= crate::tolerances::SINGULARITY_TOL {
        return (0.0, [0.0, 0.0, 0.0]);
    }
    let c = cross3(d1, d2);
    let c_len = dot3(c, c).sqrt();
    let kappa = c_len / (speed_sq * speed);
    if !kappa.is_finite() || kappa <= crate::tolerances::SINGULARITY_TOL {
        return (0.0, [0.0, 0.0, 0.0]);
    }
    let t_hat = [d1[0] / speed, d1[1] / speed, d1[2] / speed];
    let proj = dot3(d2, t_hat);
    let n_raw = [
        d2[0] - proj * t_hat[0],
        d2[1] - proj * t_hat[1],
        d2[2] - proj * t_hat[2],
    ];
    let n_len = dot3(n_raw, n_raw).sqrt();
    let normal = if n_len > crate::tolerances::SINGULARITY_TOL {
        [n_raw[0] / n_len, n_raw[1] / n_len, n_raw[2] / n_len]
    } else {
        [0.0, 0.0, 0.0]
    };
    (kappa, normal)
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
    let e = dot3(du, du);
    let f = dot3(du, dv);
    let g = dot3(dv, dv);
    let det1 = e * g - f * f;
    let fallback_dir1 = normalize_or(du, [1.0, 0.0, 0.0]);
    let fallback_dir2 = normalize_or(cross3(normal, fallback_dir1), [0.0, 1.0, 0.0]);
    if !det1.is_finite() || det1 <= crate::tolerances::SQUARED_SOLVER_TOL {
        return FaceCurvatureSample {
            k1: 0.0,
            k2: 0.0,
            dir1: fallback_dir1,
            dir2: fallback_dir2,
            gaussian: 0.0,
            mean: 0.0,
        };
    }
    let l = dot3(duu, normal);
    let m = dot3(duv, normal);
    let n = dot3(dvv, normal);

    let s11 = (g * l - f * m) / det1;
    let s12 = (g * m - f * n) / det1;
    let s21 = (-f * l + e * m) / det1;
    let s22 = (-f * m + e * n) / det1;

    let gaussian = (l * n - m * m) / det1;
    let mean = 0.5 * (s11 + s22);
    let disc = (mean * mean - gaussian).max(0.0).sqrt();
    let k1 = mean + disc;
    let k2 = mean - disc;

    let (dir1, dir2) = if (k1 - k2).abs() <= crate::tolerances::SOLVER_RELATIVE_TOL {
        (fallback_dir1, fallback_dir2)
    } else {
        let d1 = principal_direction_3d([[s11, s12], [s21, s22]], k1, du, dv, fallback_dir1);
        let d2 = normalize_or(cross3(normal, d1), fallback_dir2);
        (d1, d2)
    };

    FaceCurvatureSample {
        k1,
        k2,
        dir1,
        dir2,
        gaussian,
        mean,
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
    let v = [
        a * du[0] + b * dv[0],
        a * du[1] + b * dv[1],
        a * du[2] + b * dv[2],
    ];
    normalize_or(v, fallback)
}

pub(crate) fn project_point_on_curve(
    curve: &BRepAdaptorCurve,
    target: [f64; 3],
    t0: f64,
    t1: f64,
) -> Result<(f64, [f64; 3]), String> {
    const SAMPLES: usize = 64;
    let mut best_t = t0;
    let mut best_d2 = f64::INFINITY;
    for i in 0..=SAMPLES {
        let t = t0 + (t1 - t0) * (i as f64 / SAMPLES as f64);
        if let Ok(p) = curve.value(t) {
            let d2 = dist2([p.x(), p.y(), p.z()], target);
            if d2 < best_d2 {
                best_d2 = d2;
                best_t = t;
            }
        }
    }
    let step = (t1 - t0) / SAMPLES as f64;
    let mut lo = (best_t - step).max(t0);
    let mut hi = (best_t + step).min(t1);
    let phi = 0.5 * (5.0_f64.sqrt() - 1.0);
    for _ in 0..32 {
        if (hi - lo).abs() <= crate::tolerances::SUB_PARAMETRIC_TOL {
            break;
        }
        let c = hi - phi * (hi - lo);
        let d = lo + phi * (hi - lo);
        let dc = curve
            .value(c)
            .map(|p| dist2([p.x(), p.y(), p.z()], target))
            .unwrap_or(f64::INFINITY);
        let dd = curve
            .value(d)
            .map(|p| dist2([p.x(), p.y(), p.z()], target))
            .unwrap_or(f64::INFINITY);
        if dc < dd {
            hi = d;
        } else {
            lo = c;
        }
    }
    let t = 0.5 * (lo + hi);
    let p = curve.value(t).map_err(|cause| cause.to_string())?;
    Ok((t, [p.x(), p.y(), p.z()]))
}

fn oriented_unit_normal(du: [f64; 3], dv: [f64; 3], reversed: bool) -> [f64; 3] {
    let n = cross3(du, dv);
    let len = dot3(n, n).sqrt();
    if !len.is_finite() || len <= crate::tolerances::SINGULARITY_TOL {
        return [0.0, 0.0, if reversed { -1.0 } else { 1.0 }];
    }
    let sign = if reversed { -1.0 } else { 1.0 };
    [sign * n[0] / len, sign * n[1] / len, sign * n[2] / len]
}

fn normalize_or(v: [f64; 3], fallback: [f64; 3]) -> [f64; 3] {
    let len = dot3(v, v).sqrt();
    if !len.is_finite() || len <= crate::tolerances::SINGULARITY_TOL {
        fallback
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

fn clamp_domain(v: f64) -> f64 {
    if !v.is_finite() {
        if v.is_sign_negative() {
            -DOMAIN_CLAMP
        } else {
            DOMAIN_CLAMP
        }
    } else {
        v.clamp(-DOMAIN_CLAMP, DOMAIN_CLAMP)
    }
}

fn require_finite_scalar(v: f64, label: &str) -> Result<(), String> {
    if !v.is_finite() {
        return Err(format!("{label} {v}: expected a finite number"));
    }
    Ok(())
}

fn dist2(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}
