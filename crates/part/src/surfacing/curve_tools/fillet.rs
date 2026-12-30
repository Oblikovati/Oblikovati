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

struct FilletWedge {
    keep_left: (bool, bool),
    sign: (f64, f64),
    n_wedge: [f64; 3],
    basis: ([f64; 3], [f64; 3]),
    radius: f64,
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
    let pair = (curve_a, curve_b);
    let plane_normal = validate_coplanar_curves(curve_a, curve_b)?;
    let (wedge, seed) = init_fillet_wedge(pair, plane_normal, radius)?;
    let (u, v, center) = solve_fillet_center(pair, &wedge, seed)?;
    let arc = build_fillet_arc(pair, &wedge, (u, v), center)?;
    let trimmed = maybe_trim_inputs(curve_a, curve_b, &wedge, (u, v), trim_inputs)?;
    Ok(assemble_fillet_result(pair, arc, (u, v), trimmed))
}

// The form factors of a conic round.
const FORM_FACTORS: std::ops::RangeInclusive<f64> = 0.1..=10.0;
const CONIC_STEPS: usize = 32;

/// Compute a round that is a conic: tangent to both curves, and through the middle of the circular
/// arc of `radius`. `form_factor` 1 gives that arc; a larger factor makes a sharper round.
/// Example: `let res = conic_fillet((&line_a, &line_b), 2.0, 1.5, true)?;`.
pub fn conic_fillet(
    (a, b): (&NurbsCurve3D, &NurbsCurve3D),
    radius: f64,
    form_factor: f64,
    trim_inputs: bool,
) -> Result<CurveFilletResult, String> {
    validate_form_factor(form_factor)?;
    let mut used = radius;
    for _ in 0..CONIC_STEPS {
        let made = curve_fillet(a, b, used, trim_inputs)?;
        let (cosine, next) = conic_contact(&made.fillet_arc, radius, form_factor)?;
        if (next - used).abs() <= crate::tolerances::STRICT_GEOMETRIC_TOL * radius {
            return with_conic(made, cosine, form_factor);
        }
        used = next;
    }
    Err(format!(
        "form factor {form_factor}: expected a round of radius {radius}"
    ))
}

fn validate_form_factor(form_factor: f64) -> Result<(), String> {
    match FORM_FACTORS.contains(&form_factor) {
        true => Ok(()),
        false => Err(format!(
            "form factor {form_factor}: expected {FORM_FACTORS:?}"
        )),
    }
}

/// The cosine of half the angle of `arc`, and the radius of the arc that touches the curves where
/// the conic does. With it the middle of the conic stays in place. The cosine changes with the arc
/// only between bent curves.
fn conic_contact(arc: &NurbsCurve3D, radius: f64, factor: f64) -> Result<(f64, f64), String> {
    let cosine = half_sweep_cosine(arc)?;
    Ok((cosine, radius * (1.0 + factor * cosine) / (1.0 + cosine)))
}

fn with_conic(
    made: CurveFilletResult,
    cosine: f64,
    factor: f64,
) -> Result<CurveFilletResult, String> {
    Ok(CurveFilletResult {
        fillet_arc: conic_of_arc(made.fillet_arc, cosine, factor)?,
        ..made
    })
}

/// Cosine of half the angle of an arc, which is the angle between its chord and its start tangent.
fn half_sweep_cosine(arc: &NurbsCurve3D) -> Result<f64, String> {
    let [start, end] = arc_ends(arc);
    let chord = vec3::normalize(vec3::sub(end, start), GEOM_EPS);
    let tangent = arc.unit_tangent(arc.domain().0);
    let cosine = chord.zip(tangent).map(|(c, t)| vec3::dot(c, t));
    cosine
        .filter(|cosine| *cosine > GEOM_EPS)
        .ok_or_else(|| format!("fillet arc from {start:?} to {end:?}: expected less than 180 deg"))
}

fn arc_ends(arc: &NurbsCurve3D) -> [[f64; 3]; 2] {
    let (start, end) = arc.domain();
    [arc.eval(start), arc.eval(end)]
}

/// The conic with the end points and the end tangents of `arc`. Factor 1 keeps the arc as it is.
fn conic_of_arc(arc: NurbsCurve3D, cosine: f64, factor: f64) -> Result<NurbsCurve3D, String> {
    if factor == 1.0 {
        return Ok(arc);
    }
    let [start, end] = arc_ends(&arc);
    let tangent = arc.unit_tangent(arc.domain().0);
    let tangent = tangent.ok_or("degenerate tangent at fillet start")?;
    let reach = 0.5 * vec3::dist(start, end) / cosine;
    let corner = vec3::add(start, vec3::scale(tangent, reach));
    let weights = vec![1.0, factor * cosine, 1.0];
    let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    NurbsCurve3D::from_explicit(2, vec![start, corner, end], Some(weights), knots)
}

/// Refuse two curves that are not in a plane with the normal `given`.
/// Example: `require_fillet_plane(&line_a, &line_b, [0.0, 0.0, 1.0])?;`.
pub fn require_fillet_plane(
    curve_a: &NurbsCurve3D,
    curve_b: &NurbsCurve3D,
    given: [f64; 3],
) -> Result<(), String> {
    let normal = validate_coplanar_curves(curve_a, curve_b)?;
    let turned = vec3::norm(vec3::cross(normal, given));
    match turned <= crate::tolerances::DIRECTION_TOL * vec3::norm(given) {
        true => Ok(()),
        false => Err(format!(
            "fillet plane with the normal {given:?}: expected {normal:?}, the normal of both curves"
        )),
    }
}

fn assemble_fillet_result(
    (a, b): (&NurbsCurve3D, &NurbsCurve3D),
    fillet_arc: NurbsCurve3D,
    (param_a, param_b): (f64, f64),
    (trimmed_a, trimmed_b): (Option<NurbsCurve3D>, Option<NurbsCurve3D>),
) -> CurveFilletResult {
    CurveFilletResult {
        fillet_arc,
        tangent_point_a: a.eval(param_a),
        tangent_point_b: b.eval(param_b),
        param_a,
        param_b,
        trimmed_a,
        trimmed_b,
    }
}

fn validate_coplanar_curves(
    curve_a: &NurbsCurve3D,
    curve_b: &NurbsCurve3D,
) -> Result<[f64; 3], String> {
    let mut all_pts = curve_a.control_points.clone();
    all_pts.extend_from_slice(&curve_b.control_points);
    let (origin, normal) = best_fit_plane(&all_pts)?;
    for &p in &all_pts {
        let dist = vec3::dot(vec3::sub(p, origin), normal).abs();
        if dist > PLANE_TOL {
            return Err(format!(
                "curve_fillet requires coplanar curves (out-of-plane error {dist:.3e})"
            ));
        }
    }
    Ok(normal)
}

type CurvePair<'a> = (&'a NurbsCurve3D, &'a NurbsCurve3D);

fn init_fillet_wedge(
    pair: CurvePair<'_>,
    plane_normal: [f64; 3],
    radius: f64,
) -> Result<(FilletWedge, (f64, f64)), String> {
    let basis = orthonormal_basis(plane_normal);
    let hit = find_planar_intersection(pair.0, pair.1, basis.0, basis.1)?;
    let (keep_left, sign) = wedge_sides(pair.0, pair.1, hit.0, hit.1);
    let (n_wedge, off) = wedge_normal_and_offset(pair, hit, sign, radius)?;
    let seed = (
        seed_param(pair.0, hit.0, sign.0, off),
        seed_param(pair.1, hit.1, sign.1, off),
    );
    Ok((
        FilletWedge::new(keep_left, sign, n_wedge, basis, radius),
        seed,
    ))
}

impl FilletWedge {
    fn new(
        keep_left: (bool, bool),
        sign: (f64, f64),
        n_wedge: [f64; 3],
        basis: ([f64; 3], [f64; 3]),
        radius: f64,
    ) -> Self {
        Self {
            keep_left,
            sign,
            n_wedge,
            basis,
            radius,
        }
    }
}

fn wedge_sides(
    curve_a: &NurbsCurve3D,
    curve_b: &NurbsCurve3D,
    u_int: f64,
    v_int: f64,
) -> ((bool, bool), (f64, f64)) {
    let ((ta0, ta1), (tb0, tb1)) = (curve_a.domain(), curve_b.domain());
    let keep_a = u_int >= 0.5 * (ta0 + ta1) - crate::tolerances::DIRECTION_TOL;
    let keep_b = v_int > 0.5 * (tb0 + tb1) + crate::tolerances::DIRECTION_TOL;
    (
        (keep_a, keep_b),
        (
            if keep_a { -1.0 } else { 1.0 },
            if keep_b { -1.0 } else { 1.0 },
        ),
    )
}

fn seed_param(curve: &NurbsCurve3D, t_int: f64, sign: f64, offset_dist: f64) -> f64 {
    let (t0, t1) = curve.domain();
    (t_int + sign * offset_dist / vec3::norm(curve.d1(t_int)).max(GEOM_EPS)).clamp(t0, t1)
}

fn wedge_normal_and_offset(
    (a, b): CurvePair<'_>,
    (u, v): (f64, f64),
    (sa, sb): (f64, f64),
    r: f64,
) -> Result<([f64; 3], f64), String> {
    let d_a0 = scaled_tangent(a, u, sa, "curve_a")?;
    let d_b0 = scaled_tangent(b, v, sb, "curve_b")?;
    let cross_ab = vec3::cross(d_a0, d_b0);
    let sin_t = vec3::norm(cross_ab);
    if sin_t <= crate::tolerances::DIRECTION_TOL {
        return Err("cannot fillet collinear or tangent curves".into());
    }
    let off = r / (0.5 * vec3::dot(d_a0, d_b0).clamp(-1.0, 1.0).acos()).tan();
    Ok((vec3::scale(cross_ab, 1.0 / sin_t), off))
}

fn scaled_tangent(c: &NurbsCurve3D, t: f64, sign: f64, name: &str) -> Result<[f64; 3], String> {
    let tan = c
        .unit_tangent(t)
        .ok_or_else(|| format!("degenerate tangent on {name}"))?;
    Ok(vec3::scale(tan, sign))
}

fn offset_center(
    curve: &NurbsCurve3D,
    param: f64,
    sign: f64,
    n_wedge: [f64; 3],
    radius: f64,
    left_cross: bool,
) -> Option<[f64; 3]> {
    let d_leg = vec3::scale(curve.unit_tangent(param)?, sign);
    let inward = if left_cross {
        vec3::cross(n_wedge, d_leg)
    } else {
        vec3::cross(d_leg, n_wedge)
    };
    Some(vec3::add(curve.eval(param), vec3::scale(inward, radius)))
}

fn solve_fillet_center(
    (a, b): CurvePair<'_>,
    w: &FilletWedge,
    (mut u, mut v): (f64, f64),
) -> Result<(f64, f64, [f64; 3]), String> {
    let ((ta0, ta1), (tb0, tb1)) = (a.domain(), b.domain());
    for _ in 0..32 {
        let Some((du, dv)) = fillet_newton_step((a, b), w, (u, v))? else {
            break;
        };
        (u, v) = ((u + du).clamp(ta0, ta1), (v + dv).clamp(tb0, tb1));
    }
    let center = verify_fillet_center((a, b), w, (u, v))?;
    Ok((u, v, center))
}

fn verify_fillet_center(
    (a, b): CurvePair<'_>,
    w: &FilletWedge,
    (u, v): (f64, f64),
) -> Result<[f64; 3], String> {
    let ca = offset_center(a, u, w.sign.0, w.n_wedge, w.radius, true)
        .ok_or("fillet solve failed on curve_a")?;
    let cb = offset_center(b, v, w.sign.1, w.n_wedge, w.radius, false)
        .ok_or("fillet solve failed on curve_b")?;
    let gap = vec3::dist(ca, cb);
    if gap > crate::tolerances::COARSE_SOLVER_TOL {
        return Err(format!(
            "fillet radius {} does not fit between the two curves (center gap {gap:.3e})",
            w.radius
        ));
    }
    Ok(vec3::lerp(ca, cb, 0.5))
}

fn fillet_newton_step(
    (curve_a, curve_b): (&NurbsCurve3D, &NurbsCurve3D),
    w: &FilletWedge,
    (u, v): (f64, f64),
) -> Result<Option<(f64, f64)>, String> {
    let ca = offset_center(curve_a, u, w.sign.0, w.n_wedge, w.radius, true)
        .ok_or("degenerate curve_a during fillet solve")?;
    let cb = offset_center(curve_b, v, w.sign.1, w.n_wedge, w.radius, false)
        .ok_or("degenerate curve_b during fillet solve")?;
    let diff = vec3::sub(ca, cb);
    let (f0, f1) = (vec3::dot(diff, w.basis.0), vec3::dot(diff, w.basis.1));
    if f0 * f0 + f1 * f1 <= crate::tolerances::SQUARED_PARAMETRIC_TOL {
        return Ok(None);
    }
    let dca = center_deriv(curve_a, u, ca, w.sign.0, w.n_wedge, w.radius, true);
    let dcb = center_deriv(curve_b, v, cb, w.sign.1, w.n_wedge, w.radius, false);
    let (j00, j01) = (vec3::dot(dca, w.basis.0), -vec3::dot(dcb, w.basis.0));
    let (j10, j11) = (vec3::dot(dca, w.basis.1), -vec3::dot(dcb, w.basis.1));
    Ok(solve_2x2(j00, j01, j10, j11, -f0, -f1))
}

fn center_deriv(
    curve: &NurbsCurve3D,
    t: f64,
    c: [f64; 3],
    sign: f64,
    n_wedge: [f64; 3],
    radius: f64,
    left_cross: bool,
) -> [f64; 3] {
    let (t0, t1) = curve.domain();
    let h = (t1 - t0) * crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
    let (tp, tm) = ((t + h).min(t1), (t - h).max(t0));
    let cp = offset_center(curve, tp, sign, n_wedge, radius, left_cross).unwrap_or(c);
    let cm = offset_center(curve, tm, sign, n_wedge, radius, left_cross).unwrap_or(c);
    vec3::scale(vec3::sub(cp, cm), 1.0 / (tp - tm).max(GEOM_EPS))
}

fn build_fillet_arc(
    (a, b): CurvePair<'_>,
    w: &FilletWedge,
    (u, v): (f64, f64),
    center: [f64; 3],
) -> Result<NurbsCurve3D, String> {
    let (pa, pb) = (a.eval(u), b.eval(v));
    let u_hat = vec3::normalize(vec3::sub(pa, center), GEOM_EPS)
        .ok_or("degenerate fillet arc start vector")?;
    let t_a = a
        .unit_tangent(u)
        .ok_or("degenerate tangent at fillet start")?;
    let arc_n = vec3::normalize(vec3::cross(u_hat, vec3::scale(t_a, -w.sign.0)), GEOM_EPS)
        .ok_or("degenerate fillet arc normal")?;
    let v_hat = vec3::cross(arc_n, u_hat);
    let rel_b = vec3::sub(pb, center);
    let raw = vec3::dot(rel_b, v_hat).atan2(vec3::dot(rel_b, u_hat));
    let sweep = if raw <= GEOM_EPS { raw + TAU } else { raw };
    build_rational_arc(center, u_hat, v_hat, w.radius, sweep)
}

fn maybe_trim_inputs(
    curve_a: &NurbsCurve3D,
    curve_b: &NurbsCurve3D,
    w: &FilletWedge,
    (u, v): (f64, f64),
    trim_inputs: bool,
) -> Result<(Option<NurbsCurve3D>, Option<NurbsCurve3D>), String> {
    if !trim_inputs {
        return Ok((None, None));
    }
    Ok((
        Some(trim_at_param(curve_a, u, w.keep_left.0)?),
        Some(trim_at_param(curve_b, v, w.keep_left.1)?),
    ))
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
