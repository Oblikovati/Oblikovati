// SPDX-License-Identifier: GPL-2.0-only
//! Exact rational NURBS surface of revolution (Piegl & Tiller Section 8.5, Algorithm A8.1, #4251).

use super::{
    NurbsSurfacePatch, PrimarySurfaceError, vec_add, vec_cross, vec_dot, vec_norm, vec_normalize,
    vec_scale, vec_sub,
};
use crate::surfacing::curves::NurbsCurve3D;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// Construct an exact rational NURBS surface of revolution by sweeping `profile` around the axis
/// `(axis_origin, axis_dir)` through `angle_rad` in `(0, 2*pi]`.
///
/// Parameter `u in [0, 1]` is the revolution angle (quadratic rational arcs); parameter `v in [0, 1]`
/// is the normalized profile curve parameter.
///
/// Example:
/// ```ignore
/// let cyl = revolve_nurbs_surface(&line, [0.0; 3], [0.0, 0.0, 1.0], std::f64::consts::TAU)?;
/// ```ignore
pub fn revolve_nurbs_surface(
    profile: &NurbsCurve3D,
    axis_origin: [f64; 3],
    axis_dir: [f64; 3],
    angle_rad: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let (axis, angle) = validate_revolve_params(axis_origin, axis_dir, angle_rad)?;
    let prof = profile.normalized_domain();
    validate_profile_does_not_cross_axis(&prof, axis_origin, axis)?;
    let narcs = revolve_arc_count(angle);
    let u_knots = revolve_u_knots(narcs);
    let (cv_grid, weights) = build_revolve_grid(&prof, axis_origin, axis, angle, narcs);
    NurbsSurfacePatch::new(2, prof.degree, u_knots, prof.knots, cv_grid, Some(weights))
}

fn validate_revolve_params(
    origin: [f64; 3],
    dir: [f64; 3],
    angle: f64,
) -> Result<([f64; 3], f64), PrimarySurfaceError> {
    let err = PrimarySurfaceError::InvalidInput;
    if !angle.is_finite()
        || angle <= crate::tolerances::DIRECTION_TOL
        || angle > TAU + crate::tolerances::GEOMETRIC_COINCIDENCE_TOL
    {
        return Err(err(format!("revolve angle {angle} must be in (0, 2*pi]")));
    }
    if origin.iter().any(|c| !c.is_finite()) {
        return Err(err("revolve axis_origin must be finite".into()));
    }
    let axis = vec_normalize(dir).ok_or_else(|| err("revolve axis_dir must be non-zero".into()))?;
    Ok((axis, angle.min(TAU)))
}

fn revolve_arc_count(angle: f64) -> usize {
    let tol = crate::tolerances::DIRECTION_TOL;
    if angle <= FRAC_PI_2 + tol {
        1
    } else if angle <= PI + tol {
        2
    } else if angle <= 3.0 * FRAC_PI_2 + tol {
        3
    } else {
        4
    }
}

fn revolve_u_knots(narcs: usize) -> Vec<f64> {
    let mut u_knots = Vec::with_capacity(2 * narcs + 4);
    u_knots.extend_from_slice(&[0.0, 0.0, 0.0]);
    for seg in 1..narcs {
        let kv = (seg as f64) / (narcs as f64);
        u_knots.extend_from_slice(&[kv, kv]);
    }
    u_knots.extend_from_slice(&[1.0, 1.0, 1.0]);
    u_knots
}

fn build_revolve_grid(
    prof: &NurbsCurve3D,
    origin: [f64; 3],
    axis: [f64; 3],
    angle: f64,
    narcs: usize,
) -> (Vec<Vec<[f64; 3]>>, Vec<Vec<f64>>) {
    let (nv, nu) = (prof.control_points.len(), 2 * narcs + 1);
    let (arc, frame) = (revolve_arc_params(angle, narcs), (origin, axis));
    let (mut cv, mut wt) = (vec![vec![[0.0; 3]; nv]; nu], vec![vec![1.0; nv]; nu]);
    for j in 0..nv {
        let wj = prof.weights.as_ref().map_or(1.0, |ws| ws[j]);
        let pt = (prof.control_points[j], wj);
        fill_revolve_column((&mut cv, &mut wt), j, pt, frame, arc);
    }
    (cv, wt)
}

fn revolve_arc_params(angle: f64, narcs: usize) -> (usize, f64, f64) {
    (
        narcs,
        angle / narcs as f64,
        (angle / (2.0 * narcs as f64)).cos(),
    )
}

fn fill_revolve_column(
    grid: (&mut [Vec<[f64; 3]>], &mut [Vec<f64>]),
    j: usize,
    (pj, wj): ([f64; 3], f64),
    (origin, axis): ([f64; 3], [f64; 3]),
    (narcs, dtheta, wm): (usize, f64, f64),
) {
    let c = vec_add(origin, vec_scale(axis, vec_dot(vec_sub(pj, origin), axis)));
    let radial = vec_sub(pj, c);
    let r = vec_norm(radial);
    if r < crate::tolerances::SINGULARITY_TOL {
        return fill_axis_pole_column(grid, j, c, (wj, wm), narcs);
    }
    let xh = vec_scale(radial, 1.0 / r);
    let frame = (c, xh, vec_cross(axis, xh));
    fill_arc_column(grid, j, frame, (r, wj, wm), (narcs, dtheta));
}

fn fill_axis_pole_column(
    (cv_grid, weights): (&mut [Vec<[f64; 3]>], &mut [Vec<f64>]),
    j: usize,
    center: [f64; 3],
    (wj, wm): (f64, f64),
    narcs: usize,
) {
    for m in 0..=narcs {
        (cv_grid[2 * m][j], weights[2 * m][j]) = (center, wj);
        if m < narcs {
            (cv_grid[2 * m + 1][j], weights[2 * m + 1][j]) = (center, wj * wm);
        }
    }
}

fn fill_arc_column(
    (cv, wt): (&mut [Vec<[f64; 3]>], &mut [Vec<f64>]),
    j: usize,
    (c, xh, yh): ([f64; 3], [f64; 3], [f64; 3]),
    (r, wj, wm): (f64, f64, f64),
    (narcs, dtheta): (usize, f64),
) {
    let pt = |rad: f64, th: f64| {
        let (s, cs) = th.sin_cos();
        vec_add(c, vec_add(vec_scale(xh, rad * cs), vec_scale(yh, rad * s)))
    };
    for m in 0..=narcs {
        (cv[2 * m][j], wt[2 * m][j]) = (pt(r, (m as f64) * dtheta), wj);
        if m < narcs {
            let tm = ((m as f64) + 0.5) * dtheta;
            (cv[2 * m + 1][j], wt[2 * m + 1][j]) = (pt(r / wm, tm), wj * wm);
        }
    }
}

/// Reject profile curves that cross the revolution axis (opposite radial half-planes),
/// while allowing poles that lie directly on the axis (e.g. sphere/cone endpoints).
fn validate_profile_does_not_cross_axis(
    prof: &NurbsCurve3D,
    origin: [f64; 3],
    axis: [f64; 3],
) -> Result<(), PrimarySurfaceError> {
    let mut ref_r: Option<[f64; 3]> = None;
    for i in 0..=16 {
        let Some(rh) = profile_radial_unit(prof.eval((i as f64) / 16.0), origin, axis) else {
            continue;
        };
        if ref_r.is_some_and(|r0| vec_dot(r0, rh) < -0.5 && vec_norm(vec_cross(r0, rh)) < 1e-3) {
            return Err(PrimarySurfaceError::DegenerateGeometry(
                "profile curve crosses the revolve axis".into(),
            ));
        }
        ref_r.get_or_insert(rh);
    }
    Ok(())
}

fn profile_radial_unit(p: [f64; 3], axis_origin: [f64; 3], axis: [f64; 3]) -> Option<[f64; 3]> {
    let rel = vec_sub(p, axis_origin);
    let radial = vec_sub(rel, vec_scale(axis, vec_dot(rel, axis)));
    let r = vec_norm(radial);
    (r >= crate::tolerances::DIRECTION_TOL).then(|| vec_scale(radial, 1.0 / r))
}
