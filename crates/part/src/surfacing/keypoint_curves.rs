// SPDX-License-Identifier: GPL-2.0-only
//! Exact rational NURBS representations for keypoint primitives: line, 3-point arc,
//! circle, and ellipse (Milestone M49, #4250).

use super::curves::NurbsCurve3D;
use crate::vec3;
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, TAU};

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

    let a = vec3::sub(mid, p0);
    let b = vec3::sub(p1, p0);
    let n = vec3::cross(a, b);
    let n_sq = vec3::norm_sq(n);
    if n_sq <= GEOM_EPS * GEOM_EPS {
        return Err("keypoint arc points are collinear or coincident".into());
    }

    let r0 = vec3::scale(
        vec3::add(
            vec3::scale(vec3::cross(n, a), vec3::norm_sq(b)),
            vec3::scale(vec3::cross(b, n), vec3::norm_sq(a)),
        ),
        0.5 / n_sq,
    );
    let center = vec3::add(p0, r0);
    let radius = vec3::norm(r0);
    let normal = vec3::scale(n, 1.0 / n_sq.sqrt());
    let u_hat = vec3::normalize(vec3::sub(p0, center), GEOM_EPS)
        .ok_or_else(|| "degenerate arc radius".to_string())?;
    let v_hat = vec3::cross(normal, u_hat);

    let d1 = vec3::sub(p1, center);
    let mut sweep = vec3::dot(d1, v_hat).atan2(vec3::dot(d1, u_hat));
    if sweep <= GEOM_EPS {
        sweep += TAU;
    }

    build_rational_arc(center, u_hat, v_hat, radius, sweep)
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

/// Construct an exact 4-quadrant rational quadratic NURBS ellipse from `center` and
/// semi-axis vectors `major_axis` and `minor_axis`.
/// Example: `keypoint_ellipse([0.0; 3], [6.0, 0.0, 0.0], [0.0, 3.0, 0.0])?`.
pub fn keypoint_ellipse(
    center: [f64; 3],
    major_axis: [f64; 3],
    minor_axis: [f64; 3],
) -> Result<NurbsCurve3D, String> {
    validate_point(center, "center")?;
    validate_point(major_axis, "major_axis")?;
    validate_point(minor_axis, "minor_axis")?;

    let a_len = vec3::norm(major_axis);
    let b_len = vec3::norm(minor_axis);
    if a_len <= GEOM_EPS || b_len <= GEOM_EPS {
        return Err("keypoint ellipse semi-axis vectors must be non-zero".into());
    }
    let cross_len = vec3::norm(vec3::cross(major_axis, minor_axis));
    if cross_len <= GEOM_EPS * a_len * b_len {
        return Err("keypoint ellipse major and minor axis vectors are collinear".into());
    }

    let m = major_axis;
    let n = minor_axis;
    let poles = vec![
        vec3::add(center, m),
        vec3::add(vec3::add(center, m), n),
        vec3::add(center, n),
        vec3::add(vec3::sub(center, m), n),
        vec3::sub(center, m),
        vec3::sub(vec3::sub(center, m), n),
        vec3::sub(center, n),
        vec3::sub(vec3::add(center, m), n),
        vec3::add(center, m),
    ];
    let w = FRAC_1_SQRT_2;
    let weights = vec![1.0, w, 1.0, w, 1.0, w, 1.0, w, 1.0];
    let knots = vec![
        0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
    ];
    NurbsCurve3D::from_explicit(2, poles, Some(weights), knots)
}

fn build_rational_arc(
    center: [f64; 3],
    u_hat: [f64; 3],
    v_hat: [f64; 3],
    radius: f64,
    sweep: f64,
) -> Result<NurbsCurve3D, String> {
    let n_segs = (sweep / FRAC_PI_2).ceil().clamp(1.0, 4.0) as usize;
    let seg_angle = sweep / n_segs as f64;
    let half_angle = 0.5 * seg_angle;
    let w_mid = half_angle.cos();
    let shoulder_r = radius / w_mid;

    let mut poles = Vec::with_capacity(2 * n_segs + 1);
    let mut weights = Vec::with_capacity(2 * n_segs + 1);
    let circle_pt = |ang: f64, r: f64| {
        vec3::add(
            center,
            vec3::add(
                vec3::scale(u_hat, r * ang.cos()),
                vec3::scale(v_hat, r * ang.sin()),
            ),
        )
    };

    poles.push(circle_pt(0.0, radius));
    weights.push(1.0);
    for seg in 0..n_segs {
        let a_mid = (seg as f64 + 0.5) * seg_angle;
        let a_end = (seg + 1) as f64 * seg_angle;
        poles.push(circle_pt(a_mid, shoulder_r));
        weights.push(w_mid);
        // Snap closing pole for full circles so start and end coincide identically.
        let end_pt = if seg + 1 == n_segs && (sweep - TAU).abs() <= GEOM_EPS {
            poles[0]
        } else {
            circle_pt(a_end, radius)
        };
        poles.push(end_pt);
        weights.push(1.0);
    }

    let mut knots = Vec::with_capacity(2 * n_segs + 4);
    knots.extend([0.0, 0.0, 0.0]);
    for seg in 1..n_segs {
        let k = seg as f64 / n_segs as f64;
        knots.push(k);
        knots.push(k);
    }
    knots.extend([1.0, 1.0, 1.0]);
    NurbsCurve3D::from_explicit(2, poles, Some(weights), knots)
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
