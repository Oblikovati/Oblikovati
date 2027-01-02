// SPDX-License-Identifier: GPL-2.0-only
//! Helper functions for differential curve and surface evaluation.

use super::differential::{
    BodyEdgeEvaluateOutput, EDGE_EVAL_CLOSEST_POINT, EDGE_EVAL_CURVATURE, EDGE_EVAL_POINT,
    EDGE_EVAL_SECOND_DERIVATIVE, EDGE_EVAL_TANGENT, FACE_EVAL_CURVATURE,
    FACE_EVAL_SECOND_DERIVATIVES, FaceCurvatureSample, FaceDifferentialOutput,
    FaceSecondDerivativeSample, compute_surface_curvature, curve_curvature_and_normal,
};
use super::{curve_nearest::nearest_on_curve, require_finite_point};
use crate::vec3::{cross as cross3, dot as dot3};
use martensite_tkbrep::brep_adaptor::{BRepAdaptorCurve, BRepAdaptorSurface};
use martensite_tkg3d::adaptor3d::{Adaptor3dCurve, Adaptor3dSurface};

const DOMAIN_CLAMP: f64 = 1e6;

pub(super) fn eval_edge_mode(
    curve: &BRepAdaptorCurve,
    mode: &str,
    param_inputs: &[f64],
    raw_inputs: &[f64],
    param_range: [f64; 2],
) -> Result<BodyEdgeEvaluateOutput, String> {
    match mode {
        EDGE_EVAL_POINT => eval_edge_point(curve, param_inputs, param_range),
        EDGE_EVAL_TANGENT => eval_edge_tangent(curve, param_inputs, param_range),
        EDGE_EVAL_SECOND_DERIVATIVE => eval_edge_d2(curve, param_inputs, param_range),
        EDGE_EVAL_CURVATURE => eval_edge_curvature(curve, param_inputs, param_range),
        EDGE_EVAL_CLOSEST_POINT => eval_edge_closest(curve, raw_inputs, param_range),
        other => Err(format!(
            "unknown edge-evaluate mode {other:?} (want {EDGE_EVAL_POINT:?}, \
             {EDGE_EVAL_TANGENT:?}, {EDGE_EVAL_SECOND_DERIVATIVE:?}, \
             {EDGE_EVAL_CURVATURE:?} or {EDGE_EVAL_CLOSEST_POINT:?})"
        )),
    }
}

fn empty_edge_output(param_range: [f64; 2]) -> BodyEdgeEvaluateOutput {
    BodyEdgeEvaluateOutput {
        points: None,
        tangents: None,
        second_derivatives: None,
        curvatures: None,
        curvature_normals: None,
        params: None,
        param_range,
    }
}

fn non_empty(v: Vec<f64>) -> Option<Vec<f64>> {
    (!v.is_empty()).then_some(v)
}

fn eval_edge_point(
    curve: &BRepAdaptorCurve,
    params: &[f64],
    param_range: [f64; 2],
) -> Result<BodyEdgeEvaluateOutput, String> {
    let mut points = Vec::new();
    for &t in params {
        require_finite_scalar(t, "parameter")?;
        let p = curve
            .value(t)
            .map_err(|cause| format!("edgeEvaluate point: {cause}"))?;
        points.extend_from_slice(&[p.x(), p.y(), p.z()]);
    }
    Ok(BodyEdgeEvaluateOutput {
        points: non_empty(points),
        ..empty_edge_output(param_range)
    })
}

fn eval_edge_tangent(
    curve: &BRepAdaptorCurve,
    params: &[f64],
    param_range: [f64; 2],
) -> Result<BodyEdgeEvaluateOutput, String> {
    let (mut points, mut tangents) = (Vec::new(), Vec::new());
    for &t in params {
        require_finite_scalar(t, "parameter")?;
        let (p, d1) = curve
            .d1(t)
            .map_err(|cause| format!("edgeEvaluate tangent: {cause}"))?;
        points.extend_from_slice(&[p.x(), p.y(), p.z()]);
        tangents.extend_from_slice(&[d1.x(), d1.y(), d1.z()]);
    }
    Ok(BodyEdgeEvaluateOutput {
        points: non_empty(points),
        tangents: non_empty(tangents),
        ..empty_edge_output(param_range)
    })
}

fn eval_edge_d2(
    curve: &BRepAdaptorCurve,
    params: &[f64],
    param_range: [f64; 2],
) -> Result<BodyEdgeEvaluateOutput, String> {
    let mut out = empty_edge_output(param_range);
    let (mut pts, mut tans, mut d2s) = (Vec::new(), Vec::new(), Vec::new());
    for &t in params {
        let (p, d1, d2) = eval_edge_d2_at(curve, t, "secondDerivative")?;
        pts.extend_from_slice(&p);
        tans.extend_from_slice(&d1);
        d2s.extend_from_slice(&d2);
    }
    (out.points, out.tangents, out.second_derivatives) =
        (non_empty(pts), non_empty(tans), non_empty(d2s));
    Ok(out)
}

type Vec3Triple = ([f64; 3], [f64; 3], [f64; 3]);

fn eval_edge_d2_at(curve: &BRepAdaptorCurve, t: f64, mode: &str) -> Result<Vec3Triple, String> {
    require_finite_scalar(t, "parameter")?;
    let (p, d1, d2) = curve
        .d2(t)
        .map_err(|cause| format!("edgeEvaluate {mode}: {cause}"))?;
    Ok((
        [p.x(), p.y(), p.z()],
        [d1.x(), d1.y(), d1.z()],
        [d2.x(), d2.y(), d2.z()],
    ))
}

fn eval_edge_curvature(
    curve: &BRepAdaptorCurve,
    params: &[f64],
    param_range: [f64; 2],
) -> Result<BodyEdgeEvaluateOutput, String> {
    let mut out = empty_edge_output(param_range);
    let (mut pts, mut tans, mut curvs, mut norms) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for &t in params {
        let (p, d1, d2) = eval_edge_d2_at(curve, t, "curvature")?;
        let (kappa, normal) = curve_curvature_and_normal(d1, d2);
        pts.extend_from_slice(&p);
        tans.extend_from_slice(&d1);
        curvs.push(kappa);
        norms.extend_from_slice(&normal);
    }
    (out.points, out.tangents) = (non_empty(pts), non_empty(tans));
    (out.curvatures, out.curvature_normals) = (non_empty(curvs), non_empty(norms));
    Ok(out)
}

fn eval_edge_closest(
    curve: &BRepAdaptorCurve,
    raw_inputs: &[f64],
    [t0, t1]: [f64; 2],
) -> Result<BodyEdgeEvaluateOutput, String> {
    let (mut points, mut params) = (Vec::new(), Vec::new());
    for &target in raw_inputs.as_chunks::<3>().0 {
        require_finite_point(target, "input point")?;
        let foot = nearest_on_curve(curve, target, [t0, t1])?;
        points.extend_from_slice(&foot.place);
        params.push(foot.parameter);
    }
    Ok(BodyEdgeEvaluateOutput {
        points: non_empty(points),
        params: non_empty(params),
        ..empty_edge_output([t0, t1])
    })
}

struct FaceDiffReq<'a> {
    surf: &'a BRepAdaptorSurface,
    reversed: bool,
    params: &'a [f64],
    range: Vec<f64>,
}

pub(super) fn eval_face_diff_mode(
    surf: &BRepAdaptorSurface,
    reversed: bool,
    mode: &str,
    params: &[f64],
    [u_min, u_max, v_min, v_max]: [f64; 4],
) -> Result<FaceDifferentialOutput, String> {
    let range = vec![u_min, v_min, u_max, v_max];
    let req = FaceDiffReq {
        surf,
        reversed,
        params,
        range,
    };
    match mode {
        FACE_EVAL_CURVATURE => eval_face_curvature(req),
        FACE_EVAL_SECOND_DERIVATIVES => eval_face_d2(req),
        other => Err(unknown_face_diff_mode(other)),
    }
}

fn unknown_face_diff_mode(other: &str) -> String {
    format!(
        "unknown differential face-evaluate mode {other:?} \
         (want {FACE_EVAL_CURVATURE:?} or {FACE_EVAL_SECOND_DERIVATIVES:?})"
    )
}

fn eval_face_curvature(req: FaceDiffReq<'_>) -> Result<FaceDifferentialOutput, String> {
    let mut out = FaceDifferentialOutput {
        param_range: req.range,
        ..Default::default()
    };
    let (mut pts, mut norms, mut curv) = (Vec::new(), Vec::new(), Vec::new());
    for pair in req.params.as_chunks::<2>().0 {
        let (pt, normal, sample) =
            eval_face_curvature_at(req.surf, req.reversed, pair[0], pair[1])?;
        pts.extend_from_slice(&pt);
        norms.extend_from_slice(&normal);
        curv.push(sample);
    }
    (out.points, out.normals) = (non_empty(pts), non_empty(norms));
    out.curvature = (!curv.is_empty()).then_some(curv);
    Ok(out)
}

pub(super) fn eval_face_curvature_at(
    surf: &BRepAdaptorSurface,
    reversed: bool,
    u: f64,
    v: f64,
) -> Result<([f64; 3], [f64; 3], FaceCurvatureSample), String> {
    let d2 = surf
        .d2(u, v)
        .map_err(|cause| format!("faceEvaluate curvature: {cause}"))?;
    let du = [d2.d1u.x(), d2.d1u.y(), d2.d1u.z()];
    let dv = [d2.d1v.x(), d2.d1v.y(), d2.d1v.z()];
    let duu = [d2.d2u.x(), d2.d2u.y(), d2.d2u.z()];
    let duv = [d2.d2uv.x(), d2.d2uv.y(), d2.d2uv.z()];
    let dvv = [d2.d2v.x(), d2.d2v.y(), d2.d2v.z()];
    let normal = oriented_unit_normal(du, dv, reversed);
    let sample = compute_surface_curvature(du, dv, duu, duv, dvv, normal);
    Ok(([d2.point.x(), d2.point.y(), d2.point.z()], normal, sample))
}

fn eval_face_d2(req: FaceDiffReq<'_>) -> Result<FaceDifferentialOutput, String> {
    let mut out = FaceDifferentialOutput {
        param_range: req.range,
        ..Default::default()
    };
    let (mut pts, mut u_tans, mut v_tans, mut d2s) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for pair in req.params.as_chunks::<2>().0 {
        let (p, du, dv, sample) = eval_face_d2_at(req.surf, pair[0], pair[1])?;
        pts.extend_from_slice(&p);
        u_tans.extend_from_slice(&du);
        v_tans.extend_from_slice(&dv);
        d2s.push(sample);
    }
    out.points = non_empty(pts);
    out.u_tangents = non_empty(u_tans);
    out.v_tangents = non_empty(v_tans);
    out.second_derivatives = (!d2s.is_empty()).then_some(d2s);
    Ok(out)
}

type FaceD2Tuple = ([f64; 3], [f64; 3], [f64; 3], FaceSecondDerivativeSample);

fn eval_face_d2_at(surf: &BRepAdaptorSurface, u: f64, v: f64) -> Result<FaceD2Tuple, String> {
    let d2 = surf
        .d2(u, v)
        .map_err(|cause| format!("faceEvaluate secondDerivatives: {cause}"))?;
    let sample = FaceSecondDerivativeSample {
        duu: [d2.d2u.x(), d2.d2u.y(), d2.d2u.z()],
        duv: [d2.d2uv.x(), d2.d2uv.y(), d2.d2uv.z()],
        dvv: [d2.d2v.x(), d2.d2v.y(), d2.d2v.z()],
    };
    Ok((
        [d2.point.x(), d2.point.y(), d2.point.z()],
        [d2.d1u.x(), d2.d1u.y(), d2.d1u.z()],
        [d2.d1v.x(), d2.d1v.y(), d2.d1v.z()],
        sample,
    ))
}

pub(super) fn clamped_surface_bounds(surf: &BRepAdaptorSurface) -> Result<[f64; 4], String> {
    let u_min = clamp_domain(surf.first_u_parameter().map_err(|c| c.to_string())?);
    let u_max = clamp_domain(surf.last_u_parameter().map_err(|c| c.to_string())?);
    let v_min = clamp_domain(surf.first_v_parameter().map_err(|c| c.to_string())?);
    let v_max = clamp_domain(surf.last_v_parameter().map_err(|c| c.to_string())?);
    Ok([u_min, u_max, v_min, v_max])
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
