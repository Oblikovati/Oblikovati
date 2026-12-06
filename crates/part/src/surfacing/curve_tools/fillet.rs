// SPDX-License-Identifier: GPL-2.0-only
//! Exact rational quadratic curve filleting with optional input curve trimming
//! (Milestone M49 Step 6B-2, #4250, #4254).

use super::math::{
    GEOM_EPS, PLANE_TOL, best_fit_plane, build_rational_arc, find_planar_intersection,
    orthonormal_basis, solve_2x2,
};
use crate::surfacing::align_rebuild::detach_curve_at;
use crate::surfacing::curves::NurbsCurve3D;
use crate::vec3;
use serde::{Deserialize, Serialize};
use std::f64::consts::TAU;

/// Output of [`curve_fillet`] containing the exact rational circular arc and optional trimmed inputs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurveFilletResult {
    /// Exact rational quadratic NURBS circular arc tangent to both input curves.
    pub fillet_arc: NurbsCurve3D,
    /// Tangent point on `curve_a`.
    pub tangent_point_a: [f64; 3],
    /// Tangent point on `curve_b`.
    pub tangent_point_b: [f64; 3],
    /// Parameter on `curve_a` at the fillet tangent point.
    pub param_a: f64,
    /// Parameter on `curve_b` at the fillet tangent point.
    pub param_b: f64,
    /// Trimmed `curve_a` when `trim_inputs` is `true`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trimmed_a: Option<NurbsCurve3D>,
    /// Trimmed `curve_b` when `trim_inputs` is `true`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trimmed_b: Option<NurbsCurve3D>,
}

/// Compute an exact rational quadratic circular arc fillet of `radius` tangent to two coplanar
/// intersecting curves, optionally trimming the input curves at the tangent points.
/// Example: `let res = curve_fillet(&line_a, &line_b, 2.0, true)?;`.
pub fn curve_fillet(
    curve_a: &NurbsCurve3D,
    curve_b: &NurbsCurve3D,
    radius: f64,
    trim_inputs: bool,
) -> Result<CurveFilletResult, String> {
    if !radius.is_finite() || radius <= GEOM_EPS {
        return Err(format!(
            "fillet radius {radius} must be finite and positive"
        ));
    }
    let mut all_pts = curve_a.control_points.clone();
    all_pts.extend_from_slice(&curve_b.control_points);
    let (plane_origin, plane_normal) = best_fit_plane(&all_pts)?;
    for &p in &all_pts {
        let dist = vec3::dot(vec3::sub(p, plane_origin), plane_normal).abs();
        if dist > PLANE_TOL {
            return Err(format!(
                "curve_fillet requires coplanar curves (out-of-plane error {dist:.3e})"
            ));
        }
    }
    let (e_u, e_v) = orthonormal_basis(plane_normal);
    let (u_int, v_int) = find_planar_intersection(curve_a, curve_b, e_u, e_v)?;

    let (ta0, ta1) = curve_a.domain();
    let (tb0, tb1) = curve_b.domain();
    let keep_left_a = u_int >= 0.5 * (ta0 + ta1) - crate::tolerances::DIRECTION_TOL;
    let keep_left_b = v_int > 0.5 * (tb0 + tb1) + crate::tolerances::DIRECTION_TOL;
    let sign_a = if keep_left_a { -1.0 } else { 1.0 };
    let sign_b = if keep_left_b { -1.0 } else { 1.0 };

    let ta_int = curve_a
        .unit_tangent(u_int)
        .ok_or_else(|| "degenerate tangent on curve_a at intersection".to_string())?;
    let tb_int = curve_b
        .unit_tangent(v_int)
        .ok_or_else(|| "degenerate tangent on curve_b at intersection".to_string())?;
    let d_a0 = vec3::scale(ta_int, sign_a);
    let d_b0 = vec3::scale(tb_int, sign_b);
    let cross_ab = vec3::cross(d_a0, d_b0);
    let sin_theta = vec3::norm(cross_ab);
    if sin_theta <= crate::tolerances::DIRECTION_TOL {
        return Err("cannot fillet collinear or tangent curves".into());
    }
    let n_wedge = vec3::scale(cross_ab, 1.0 / sin_theta);
    let theta = vec3::dot(d_a0, d_b0).clamp(-1.0, 1.0).acos();
    let offset_dist = radius / (0.5 * theta).tan();

    let speed_a = vec3::norm(curve_a.d1(u_int)).max(GEOM_EPS);
    let speed_b = vec3::norm(curve_b.d1(v_int)).max(GEOM_EPS);
    let mut u = (u_int + sign_a * offset_dist / speed_a).clamp(ta0, ta1);
    let mut v = (v_int + sign_b * offset_dist / speed_b).clamp(tb0, tb1);

    let center_a = |param: f64| -> Option<[f64; 3]> {
        let t = curve_a.unit_tangent(param)?;
        let d_leg = vec3::scale(t, sign_a);
        let inward = vec3::cross(n_wedge, d_leg);
        Some(vec3::add(curve_a.eval(param), vec3::scale(inward, radius)))
    };
    let center_b = |param: f64| -> Option<[f64; 3]> {
        let t = curve_b.unit_tangent(param)?;
        let d_leg = vec3::scale(t, sign_b);
        let inward = vec3::cross(d_leg, n_wedge);
        Some(vec3::add(curve_b.eval(param), vec3::scale(inward, radius)))
    };

    let h_u = (ta1 - ta0) * crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
    let h_v = (tb1 - tb0) * crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
    for _ in 0..32 {
        let ca = center_a(u).ok_or_else(|| "degenerate curve_a during fillet solve".to_string())?;
        let cb = center_b(v).ok_or_else(|| "degenerate curve_b during fillet solve".to_string())?;
        let diff = vec3::sub(ca, cb);
        let f0 = vec3::dot(diff, e_u);
        let f1 = vec3::dot(diff, e_v);
        if f0 * f0 + f1 * f1 <= crate::tolerances::SQUARED_PARAMETRIC_TOL {
            break;
        }
        let u_p = (u + h_u).min(ta1);
        let u_m = (u - h_u).max(ta0);
        let v_p = (v + h_v).min(tb1);
        let v_m = (v - h_v).max(tb0);
        let dca = vec3::scale(
            vec3::sub(center_a(u_p).unwrap_or(ca), center_a(u_m).unwrap_or(ca)),
            1.0 / (u_p - u_m).max(GEOM_EPS),
        );
        let dcb = vec3::scale(
            vec3::sub(center_b(v_p).unwrap_or(cb), center_b(v_m).unwrap_or(cb)),
            1.0 / (v_p - v_m).max(GEOM_EPS),
        );
        let Some((du, dv)) = solve_2x2(
            vec3::dot(dca, e_u),
            -vec3::dot(dcb, e_u),
            vec3::dot(dca, e_v),
            -vec3::dot(dcb, e_v),
            -f0,
            -f1,
        ) else {
            break;
        };
        u = (u + du).clamp(ta0, ta1);
        v = (v + dv).clamp(tb0, tb1);
    }

    let ca = center_a(u).ok_or_else(|| "fillet solve failed on curve_a".to_string())?;
    let cb = center_b(v).ok_or_else(|| "fillet solve failed on curve_b".to_string())?;
    if vec3::dist(ca, cb) > crate::tolerances::COARSE_SOLVER_TOL {
        return Err(format!(
            "fillet radius {radius} does not fit between the two curves (center gap {:.3e})",
            vec3::dist(ca, cb)
        ));
    }
    let center = vec3::lerp(ca, cb, 0.5);
    let pa = curve_a.eval(u);
    let pb = curve_b.eval(v);
    let u_hat = vec3::normalize(vec3::sub(pa, center), GEOM_EPS)
        .ok_or_else(|| "degenerate fillet arc start vector".to_string())?;
    let flow_a = vec3::scale(
        curve_a
            .unit_tangent(u)
            .ok_or_else(|| "degenerate tangent at fillet start".to_string())?,
        -sign_a,
    );
    let arc_normal = vec3::normalize(vec3::cross(u_hat, flow_a), GEOM_EPS)
        .ok_or_else(|| "degenerate fillet arc normal".to_string())?;
    let v_hat = vec3::cross(arc_normal, u_hat);
    let rel_b = vec3::sub(pb, center);
    let mut sweep = vec3::dot(rel_b, v_hat).atan2(vec3::dot(rel_b, u_hat));
    if sweep <= GEOM_EPS {
        sweep += TAU;
    }
    let fillet_arc = build_rational_arc(center, u_hat, v_hat, radius, sweep)?;

    let (trimmed_a, trimmed_b) = if trim_inputs {
        let ta = trim_at_param(curve_a, u, keep_left_a)?;
        let tb = trim_at_param(curve_b, v, keep_left_b)?;
        (Some(ta), Some(tb))
    } else {
        (None, None)
    };

    Ok(CurveFilletResult {
        fillet_arc,
        tangent_point_a: pa,
        tangent_point_b: pb,
        param_a: u,
        param_b: v,
        trimmed_a,
        trimmed_b,
    })
}

fn trim_at_param(curve: &NurbsCurve3D, u: f64, keep_left: bool) -> Result<NurbsCurve3D, String> {
    let (t0, t1) = curve.domain();
    let eps = crate::tolerances::DIRECTION_TOL * (t1 - t0).max(1.0);
    if u <= t0 + eps || u >= t1 - eps {
        return Ok(curve.clone());
    }
    let (left, right) = detach_curve_at(curve, u)?;
    Ok(if keep_left { left } else { right })
}
