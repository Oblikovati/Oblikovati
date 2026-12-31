// SPDX-License-Identifier: GPL-2.0-only
//! Helper functions for batched face evaluation and surface projection.

use super::require_finite_point;
use crate::vec3::dot as dot3;
use martensite_tkbrep::{
    brep_adaptor::BRepAdaptorSurface,
    topods::{self, Shape},
};
use martensite_tkg3d::{adaptor3d::Adaptor3dSurface, top_abs::Orientation};
use martensite_tkmath::gp::Point3;
use oblikovati_api::wire::{
    FACE_EVAL_CLOSEST_POINT, FACE_EVAL_NORMAL_AT_PARAM, FACE_EVAL_POINT_AT_PARAM,
    FACE_EVAL_TANGENTS, FaceEvaluateResult,
};

const DOMAIN_CLAMP: f64 = 1e6;

pub(super) type SurfaceD1 = ([f64; 3], [f64; 3], [f64; 3]);

pub(super) fn eval_face_mode(
    surf: &BRepAdaptorSurface,
    reversed: bool,
    mode: &str,
    param_inputs: &[f64],
    raw_inputs: &[f64],
    bounds: [f64; 4],
) -> Result<FaceEvaluateResult, String> {
    let [u_min, u_max, v_min, v_max] = bounds;
    let param_range = Some(vec![u_min, v_min, u_max, v_max]);
    match mode {
        FACE_EVAL_POINT_AT_PARAM => eval_face_points(surf, param_inputs, param_range),
        FACE_EVAL_NORMAL_AT_PARAM => eval_face_normals(surf, reversed, param_inputs, param_range),
        FACE_EVAL_TANGENTS => eval_face_tangents(surf, param_inputs, param_range),
        FACE_EVAL_CLOSEST_POINT => eval_face_closest(surf, raw_inputs, bounds, param_range),
        other => Err(unknown_face_mode(other)),
    }
}

fn unknown_face_mode(other: &str) -> String {
    format!(
        "unknown face-evaluate mode {other:?} (want {FACE_EVAL_POINT_AT_PARAM:?}, \
         {FACE_EVAL_NORMAL_AT_PARAM:?}, {FACE_EVAL_TANGENTS:?} or {FACE_EVAL_CLOSEST_POINT:?})"
    )
}

fn empty_face_result(param_range: Option<Vec<f64>>) -> FaceEvaluateResult {
    FaceEvaluateResult {
        points: None,
        normals: None,
        u_tangents: None,
        v_tangents: None,
        u_vs: None,
        curvature: None,
        second_derivatives: None,
        param_range,
    }
}

fn non_empty(v: Vec<f64>) -> Option<Vec<f64>> {
    (!v.is_empty()).then_some(v)
}

fn eval_face_points(
    surf: &BRepAdaptorSurface,
    param_inputs: &[f64],
    param_range: Option<Vec<f64>>,
) -> Result<FaceEvaluateResult, String> {
    let mut points = Vec::new();
    for pair in param_inputs.as_chunks::<2>().0 {
        let pt = surf
            .value(pair[0], pair[1])
            .map_err(|cause| format!("faceEvaluate pointAtParam: {cause}"))?;
        points.extend_from_slice(&[pt.x(), pt.y(), pt.z()]);
    }
    Ok(FaceEvaluateResult {
        points: non_empty(points),
        ..empty_face_result(param_range)
    })
}

fn eval_face_normals(
    surf: &BRepAdaptorSurface,
    reversed: bool,
    param_inputs: &[f64],
    param_range: Option<Vec<f64>>,
) -> Result<FaceEvaluateResult, String> {
    let (mut points, mut normals) = (Vec::new(), Vec::new());
    for pair in param_inputs.as_chunks::<2>().0 {
        let (pt, du, dv) = eval_d1(surf, pair[0], pair[1])?;
        let n = oriented_unit_normal(du, dv, reversed);
        points.extend_from_slice(&pt);
        normals.extend_from_slice(&n);
    }
    Ok(FaceEvaluateResult {
        points: non_empty(points),
        normals: non_empty(normals),
        ..empty_face_result(param_range)
    })
}

fn eval_face_tangents(
    surf: &BRepAdaptorSurface,
    param_inputs: &[f64],
    param_range: Option<Vec<f64>>,
) -> Result<FaceEvaluateResult, String> {
    let (mut points, mut u_tangents, mut v_tangents) = (Vec::new(), Vec::new(), Vec::new());
    for pair in param_inputs.as_chunks::<2>().0 {
        let (pt, du, dv) = eval_d1(surf, pair[0], pair[1])?;
        points.extend_from_slice(&pt);
        u_tangents.extend_from_slice(&du);
        v_tangents.extend_from_slice(&dv);
    }
    Ok(FaceEvaluateResult {
        points: non_empty(points),
        u_tangents: non_empty(u_tangents),
        v_tangents: non_empty(v_tangents),
        ..empty_face_result(param_range)
    })
}

fn eval_face_closest(
    surf: &BRepAdaptorSurface,
    raw_inputs: &[f64],
    bounds: [f64; 4],
    param_range: Option<Vec<f64>>,
) -> Result<FaceEvaluateResult, String> {
    let (mut points, mut uvs) = (Vec::new(), Vec::new());
    for &target in raw_inputs.as_chunks::<3>().0 {
        require_finite_point(target, "input point")?;
        let (u, v, pt) = project_point_on_surface(surf, target, bounds)?;
        points.extend_from_slice(&pt);
        uvs.extend_from_slice(&[u, v]);
    }
    Ok(FaceEvaluateResult {
        points: non_empty(points),
        u_vs: non_empty(uvs),
        ..empty_face_result(param_range)
    })
}

pub(super) fn eval_d1(surf: &BRepAdaptorSurface, u: f64, v: f64) -> Result<SurfaceD1, String> {
    let d1 = surf
        .d1(u, v)
        .map_err(|cause| format!("surface d1({u}, {v}): {cause}"))?;
    Ok((
        [d1.point.x(), d1.point.y(), d1.point.z()],
        [d1.d1u.x(), d1.d1u.y(), d1.d1u.z()],
        [d1.d1v.x(), d1.d1v.y(), d1.d1v.z()],
    ))
}

pub(super) fn oriented_unit_normal(du: [f64; 3], dv: [f64; 3], reversed: bool) -> [f64; 3] {
    let nx = du[1] * dv[2] - du[2] * dv[1];
    let ny = du[2] * dv[0] - du[0] * dv[2];
    let nz = du[0] * dv[1] - du[1] * dv[0];
    let len = (nx * nx + ny * ny + nz * nz).sqrt();
    if !len.is_finite() || len <= crate::tolerances::SINGULARITY_TOL {
        return [0.0, 0.0, if reversed { -1.0 } else { 1.0 }];
    }
    let sign = if reversed { -1.0 } else { 1.0 };
    [sign * nx / len, sign * ny / len, sign * nz / len]
}

/// The unit normal of a face at its place that is nearest to `at`.
pub(super) fn face_normal_near(face: &Shape, at: [f64; 3]) -> Result<[f64; 3], String> {
    let (u, v) = super::face_curves::parameters_on_face(face, at)?;
    let native = topods::face(face).map_err(|cause| cause.to_string())?;
    let surface =
        BRepAdaptorSurface::with_face(&native, true).map_err(|cause| cause.to_string())?;
    let (_, du, dv) = eval_d1(&surface, u, v)?;
    Ok(oriented_unit_normal(
        du,
        dv,
        face.orientation() == Orientation::Reversed,
    ))
}

pub(super) fn project_point_on_surface(
    surf: &BRepAdaptorSurface,
    target: [f64; 3],
    bounds: [f64; 4],
) -> Result<(f64, f64, [f64; 3]), String> {
    let (mut u, mut v) = coarse_surface_projection(surf, target, bounds);
    for _ in 0..16 {
        let Some((nu, nv, converged)) = newton_surface_step(surf, target, u, v, bounds) else {
            break;
        };
        u = nu;
        v = nv;
        if converged {
            break;
        }
    }
    let pt: Point3 = surf.value(u, v).map_err(|cause| cause.to_string())?;
    Ok((u, v, [pt.x(), pt.y(), pt.z()]))
}

fn coarse_surface_projection(
    surf: &BRepAdaptorSurface,
    target: [f64; 3],
    [u0, u1, v0, v1]: [f64; 4],
) -> (f64, f64) {
    let (mut best_u, mut best_v, mut best_d2) = (0.5 * (u0 + u1), 0.5 * (v0 + v1), f64::INFINITY);
    for iu in 0..=8_usize {
        let u = u0 + (u1 - u0) * (iu as f64 / 8.0);
        for iv in 0..=8_usize {
            let v = v0 + (v1 - v0) * (iv as f64 / 8.0);
            if let Ok(p) = surf.value(u, v) {
                let d2 = dist2([p.x(), p.y(), p.z()], target);
                if d2 < best_d2 {
                    (best_d2, best_u, best_v) = (d2, u, v);
                }
            }
        }
    }
    (best_u, best_v)
}

fn newton_surface_step(
    surf: &BRepAdaptorSurface,
    target: [f64; 3],
    u: f64,
    v: f64,
    [u0, u1, v0, v1]: [f64; 4],
) -> Option<(f64, f64, bool)> {
    let (p, du, dv) = eval_d1(surf, u, v).ok()?;
    let r = [p[0] - target[0], p[1] - target[1], p[2] - target[2]];
    let (a00, a01, a11) = (dot3(du, du), dot3(du, dv), dot3(dv, dv));
    let (b0, b1) = (-dot3(r, du), -dot3(r, dv));
    let det = a00 * a11 - a01 * a01;
    if det.abs() <= crate::tolerances::SQUARED_SOLVER_TOL {
        return None;
    }
    let nu = (u + (a11 * b0 - a01 * b1) / det).clamp(u0, u1);
    let nv = (v + (a00 * b1 - a01 * b0) / det).clamp(v0, v1);
    let converged = (nu - u).abs() + (nv - v).abs() < crate::tolerances::STRICT_GEOMETRIC_TOL;
    Some((nu, nv, converged))
}

pub(super) fn clamped_surface_bounds(surf: &BRepAdaptorSurface) -> Result<[f64; 4], String> {
    let u0 = clamp_domain(surf.first_u_parameter().map_err(|c| c.to_string())?);
    let u1 = clamp_domain(surf.last_u_parameter().map_err(|c| c.to_string())?);
    let v0 = clamp_domain(surf.first_v_parameter().map_err(|c| c.to_string())?);
    let v1 = clamp_domain(surf.last_v_parameter().map_err(|c| c.to_string())?);
    Ok([u0, u1, v0, v1])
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

fn dist2(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}
