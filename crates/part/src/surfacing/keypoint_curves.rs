// SPDX-License-Identifier: GPL-2.0-only
//! Exact rational NURBS representations for keypoint primitives: line, 3-point arc,
//! circle, and ellipse (Milestone M49, #4250).

use super::curves::NurbsCurve3D;
use crate::vec3;
use std::f64::consts::{FRAC_PI_2, TAU};

const GEOM_EPS: f64 = 1e-12;

/// Construct an exact degree-1 NURBS keypoint line segment from `p0` to `p1`.
/// Example: `keypoint_line([0.0, 0.0, 0.0], [10.0, 0.0, 0.0])?`.
pub fn keypoint_line(p0: [f64; 3], p1: [f64; 3]) -> Result<NurbsCurve3D, String> {
    validate_point(p0, "p0")?;
    validate_point(p1, "p1")?;
    if vec3::dist(p0, p1) <= GEOM_EPS {
        return Err("keypoint line endpoints coincide".into());
    }
    NurbsCurve3D::from_cvs(1, vec![p0, p1], None)
}

/// Construct an exact rational quadratic NURBS circular arc starting at `p0`,
/// passing through `mid`, and ending at `p1`.
/// Example: `keypoint_arc_three_point([5.0, 0.0, 0.0], [0.0, 5.0, 0.0], [-5.0, 0.0, 0.0])?`.
pub fn keypoint_arc_three_point(
    p0: [f64; 3],
    mid: [f64; 3],
    p1: [f64; 3],
) -> Result<NurbsCurve3D, String> {
    validate_point(p0, "p0")?;
    validate_point(mid, "mid")?;
    validate_point(p1, "p1")?;
    let (center, u_hat, v_hat, radius) = circumcenter_frame(p0, mid, p1)?;
    let sweep = arc_sweep_angle(p1, center, u_hat, v_hat);
    build_rational_arc(center, u_hat, v_hat, radius, sweep)
}

type CircumcenterFrame = ([f64; 3], [f64; 3], [f64; 3], f64);

fn circumcenter_frame(
    p0: [f64; 3],
    mid: [f64; 3],
    p1: [f64; 3],
) -> Result<CircumcenterFrame, String> {
    let (a, b) = (vec3::sub(mid, p0), vec3::sub(p1, p0));
    let n = vec3::cross(a, b);
    let n_sq = vec3::norm_sq(n);
    if n_sq <= GEOM_EPS * GEOM_EPS {
        return Err("keypoint arc points are collinear or coincident".into());
    }
    let r0 = circumcenter_offset(a, b, n, n_sq);
    let center = vec3::add(p0, r0);
    let normal = vec3::scale(n, 1.0 / n_sq.sqrt());
    let u_hat = vec3::normalize(vec3::sub(p0, center), GEOM_EPS)
        .ok_or_else(|| "degenerate arc radius".to_string())?;
    Ok((center, u_hat, vec3::cross(normal, u_hat), vec3::norm(r0)))
}

fn circumcenter_offset(a: [f64; 3], b: [f64; 3], n: [f64; 3], n_sq: f64) -> [f64; 3] {
    let num = vec3::add(
        vec3::scale(vec3::cross(n, a), vec3::norm_sq(b)),
        vec3::scale(vec3::cross(b, n), vec3::norm_sq(a)),
    );
    vec3::scale(num, 0.5 / n_sq)
}

fn arc_sweep_angle(p1: [f64; 3], center: [f64; 3], u_hat: [f64; 3], v_hat: [f64; 3]) -> f64 {
    let d1 = vec3::sub(p1, center);
    let sweep = vec3::dot(d1, v_hat).atan2(vec3::dot(d1, u_hat));
    if sweep <= GEOM_EPS {
        sweep + TAU
    } else {
        sweep
    }
}

/// Construct an exact 4-quadrant rational quadratic NURBS circle with weight `cos(pi/4)`.
/// Example: `keypoint_circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 5.0)?`.
pub fn keypoint_circle(
    center: [f64; 3],
    normal: [f64; 3],
    radius: f64,
) -> Result<NurbsCurve3D, String> {
    validate_point(center, "center")?;
    validate_point(normal, "normal")?;
    if !radius.is_finite() || radius <= GEOM_EPS {
        return Err(format!(
            "keypoint circle radius {radius} must be finite and positive"
        ));
    }
    let n_hat = vec3::normalize(normal, GEOM_EPS)
        .ok_or_else(|| "keypoint circle normal vector must be non-zero".to_string())?;
    let (u_hat, v_hat) = orthonormal_basis(n_hat);
    build_rational_arc(center, u_hat, v_hat, radius, TAU)
}

fn build_rational_arc(
    center: [f64; 3],
    u_hat: [f64; 3],
    v_hat: [f64; 3],
    radius: f64,
    sweep: f64,
) -> Result<NurbsCurve3D, String> {
    let n_segs = (sweep / FRAC_PI_2).ceil().clamp(1.0, 4.0) as usize;
    let (poles, weights) = build_arc_poles((center, u_hat, v_hat), (radius, sweep, n_segs));
    let knots = build_arc_knots(n_segs);
    NurbsCurve3D::from_explicit(2, poles, Some(weights), knots)
}

type ArcFrame = ([f64; 3], [f64; 3], [f64; 3]);

fn build_arc_poles(
    frame: ArcFrame,
    (r, sweep, n_segs): (f64, f64, usize),
) -> (Vec<[f64; 3]>, Vec<f64>) {
    let seg_angle = sweep / n_segs as f64;
    let w_mid = (0.5 * seg_angle).cos();
    let (mut poles, mut weights) = (vec![circle_point(frame, 0.0, r)], vec![1.0]);
    for seg in 0..n_segs {
        let (a_mid, a_end) = ((seg as f64 + 0.5) * seg_angle, (seg + 1) as f64 * seg_angle);
        poles.push(circle_point(frame, a_mid, r / w_mid));
        poles.push(circle_point(frame, a_end, r));
        weights.extend([w_mid, 1.0]);
    }
    if (sweep - TAU).abs() <= GEOM_EPS {
        *poles.last_mut().unwrap() = poles[0];
    }
    (poles, weights)
}

fn circle_point(frame: ([f64; 3], [f64; 3], [f64; 3]), ang: f64, r: f64) -> [f64; 3] {
    let (center, u_hat, v_hat) = frame;
    vec3::add(
        center,
        vec3::add(
            vec3::scale(u_hat, r * ang.cos()),
            vec3::scale(v_hat, r * ang.sin()),
        ),
    )
}

fn build_arc_knots(n_segs: usize) -> Vec<f64> {
    let mut knots = Vec::with_capacity(2 * n_segs + 4);
    knots.extend([0.0, 0.0, 0.0]);
    for seg in 1..n_segs {
        let k = seg as f64 / n_segs as f64;
        knots.push(k);
        knots.push(k);
    }
    knots.extend([1.0, 1.0, 1.0]);
    knots
}

fn orthonormal_basis(normal: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let ref_vec = if normal[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u_hat = vec3::normalize(vec3::cross(ref_vec, normal), GEOM_EPS).unwrap_or([1.0, 0.0, 0.0]);
    let v_hat = vec3::cross(normal, u_hat);
    (u_hat, v_hat)
}

fn validate_point(p: [f64; 3], label: &str) -> Result<(), String> {
    if p.iter().any(|c| !c.is_finite()) {
        return Err(format!("{label} has non-finite coordinates {p:?}"));
    }
    Ok(())
}

#[cfg(test)]
#[path = "keypoint_curves_tests.rs"]
mod tests;
