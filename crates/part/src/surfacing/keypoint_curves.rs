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
mod tests {
    use super::*;

    #[test]
    fn keypoint_circle_has_exact_radius_and_curvature() {
        let center = [1.5, -2.0, 3.25];
        let normal = [1.0, 2.0, 3.0];
        let radius = 4.5;
        let circle = keypoint_circle(center, normal, radius).expect("circle");
        let n_hat = vec3::normalize(normal, 1e-12).expect("normal");

        for i in 0..=40 {
            let t = i as f64 / 40.0;
            let p = circle.eval(t);
            let r_err = (vec3::dist(p, center) - radius).abs();
            assert!(r_err < 1e-12, "circle radius error {r_err} at t={t}");
            let plane_err = vec3::dot(vec3::sub(p, center), n_hat).abs();
            assert!(plane_err < 1e-12, "circle plane error {plane_err} at t={t}");
            let k_err = (circle.curvature(t) - 1.0 / radius).abs();
            assert!(k_err < 1e-10, "circle curvature error {k_err} at t={t}");
        }
        let len_err = (circle.arc_length(32) - TAU * radius).abs();
        assert!(len_err < 1e-9, "circle circumference error {len_err}");
    }

    #[test]
    fn keypoint_arc_three_point_hits_all_points_and_exact_radius() {
        let radius = 5.0;
        let p0 = [radius, 0.0, 2.0];
        let mid = [0.0, radius, 2.0];
        let p1 = [-radius * 0.5_f64.sqrt(), -radius * 0.5_f64.sqrt(), 2.0];
        let arc = keypoint_arc_three_point(p0, mid, p1).expect("3-point arc");

        assert!(vec3::dist(arc.eval(0.0), p0) < 1e-12);
        assert!(vec3::dist(arc.eval(1.0), p1) < 1e-12);

        let center = [0.0, 0.0, 2.0];
        for i in 0..=64 {
            let t = i as f64 / 64.0;
            let p = arc.eval(t);
            let r_err = (vec3::dist(p, center) - radius).abs();
            assert!(r_err < 1e-12, "arc radius error {r_err} at t={t}");
        }
        // Bisect along the monotonic arc angle to verify exact passage through `mid`.
        let mut lo = 0.0_f64;
        let mut hi = 1.0_f64;
        for _ in 0..60 {
            let tm = 0.5 * (lo + hi);
            let d = vec3::sub(arc.eval(tm), center);
            let mut ang = d[1].atan2(d[0]);
            if ang < 0.0 {
                ang += TAU;
            }
            if ang < FRAC_PI_2 {
                lo = tm;
            } else {
                hi = tm;
            }
        }
        let mid_err = vec3::dist(arc.eval(0.5 * (lo + hi)), mid);
        assert!(mid_err < 1e-12, "arc missed mid point: {mid_err}");
    }

    #[test]
    fn keypoint_ellipse_satisfies_exact_conic_equation() {
        let center = [2.0, -1.0, 0.5];
        let a = 6.0;
        let b = 2.5;
        let major = [a, 0.0, 0.0];
        let minor = [0.0, b, 0.0];
        let ellipse = keypoint_ellipse(center, major, minor).expect("ellipse");

        for i in 0..=48 {
            let t = i as f64 / 48.0;
            let d = vec3::sub(ellipse.eval(t), center);
            let conic = (d[0] / a).powi(2) + (d[1] / b).powi(2);
            let err = (conic - 1.0).abs();
            assert!(err < 1e-12, "ellipse conic error {err} at t={t}");
            assert!(d[2].abs() < 1e-12);
        }
    }

    #[test]
    fn keypoint_line_is_exact_linear_interpolation() {
        let line = keypoint_line([1.0, 2.0, 3.0], [5.0, -2.0, 7.0]).expect("line");
        assert!(vec3::dist(line.eval(0.5), [3.0, 0.0, 5.0]) < 1e-12);
        assert!(line.curvature(0.5) < 1e-12);
    }
}
