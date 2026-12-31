// SPDX-License-Identifier: GPL-2.0-only
//! Exact rational NURBS representations for keypoint primitives: line, 3-point arc,
//! circle, and ellipse (Milestone M49, #4250).

use super::curve_tools::{GEOM_EPS, build_rational_arc, orthonormal_basis, validate_point};
use super::curves::NurbsCurve3D;
use crate::vec3;
use std::f64::consts::TAU;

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

/// Construct an exact rational quadratic NURBS ellipse from its half axes. It starts at the end of
/// `major` and turns `sweep` radians to the end of `minor`; a full turn closes it.
/// Example: `keypoint_ellipse([0.0; 3], [2.0, 0.0, 0.0], [0.0, 1.0, 0.0], TAU)?`.
pub fn keypoint_ellipse(
    center: [f64; 3],
    major: [f64; 3],
    minor: [f64; 3],
    sweep: f64,
) -> Result<NurbsCurve3D, String> {
    validate_point(center, "center")?;
    for (axis, name) in [(major, "major half axis"), (minor, "minor half axis")] {
        validate_point(axis, name)?;
        if vec3::norm(axis) <= GEOM_EPS {
            return Err(format!("{name} {axis:?}: expected a length larger than 0"));
        }
    }
    // An ellipse is the affine image of the unit circle, and the weights do not change.
    build_rational_arc(center, major, minor, 1.0, sweep)
}

#[cfg(test)]
#[path = "keypoint_curves_tests.rs"]
mod tests;
