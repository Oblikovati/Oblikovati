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
    if !angle_rad.is_finite()
        || angle_rad <= crate::tolerances::DIRECTION_TOL
        || angle_rad > TAU + crate::tolerances::GEOMETRIC_COINCIDENCE_TOL
    {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "revolve angle {angle_rad} must be in (0, 2*pi]"
        )));
    }
    if axis_origin.iter().any(|c| !c.is_finite()) {
        return Err(PrimarySurfaceError::InvalidInput(
            "revolve axis_origin must be finite".into(),
        ));
    }
    let axis = vec_normalize(axis_dir).ok_or_else(|| {
        PrimarySurfaceError::InvalidInput("revolve axis_dir must be non-zero".into())
    })?;
    let angle = angle_rad.min(TAU);
    let prof = profile.normalized_domain();
    validate_profile_does_not_cross_axis(&prof, axis_origin, axis)?;
    let nv = prof.control_points.len();

    let narcs: usize = if angle <= FRAC_PI_2 + crate::tolerances::DIRECTION_TOL {
        1
    } else if angle <= PI + crate::tolerances::DIRECTION_TOL {
        2
    } else if angle <= 3.0 * FRAC_PI_2 + crate::tolerances::DIRECTION_TOL {
        3
    } else {
        4
    };
    let dtheta = angle / (narcs as f64);
    let wm = (dtheta * 0.5).cos();
    let nu = 2 * narcs + 1;

    let mut u_knots = Vec::with_capacity(nu + 3);
    u_knots.extend_from_slice(&[0.0, 0.0, 0.0]);
    for seg in 1..narcs {
        let kv = (seg as f64) / (narcs as f64);
        u_knots.push(kv);
        u_knots.push(kv);
    }
    u_knots.extend_from_slice(&[1.0, 1.0, 1.0]);

    let mut cv_grid = vec![vec![[0.0; 3]; nv]; nu];
    let mut weights = vec![vec![1.0; nv]; nu];

    for j in 0..nv {
        let pj = prof.control_points[j];
        let wj = prof.weights.as_ref().map_or(1.0, |ws| ws[j]);
        let rel = vec_sub(pj, axis_origin);
        let proj_len = vec_dot(rel, axis);
        let center = vec_add(axis_origin, vec_scale(axis, proj_len));
        let radial = vec_sub(pj, center);
        let radius = vec_norm(radial);

        if radius < crate::tolerances::SINGULARITY_TOL {
            // Pole lies on the revolution axis (e.g., sphere poles).
            for m in 0..=narcs {
                cv_grid[2 * m][j] = center;
                weights[2 * m][j] = wj;
                if m < narcs {
                    cv_grid[2 * m + 1][j] = center;
                    weights[2 * m + 1][j] = wj * wm;
                }
            }
            continue;
        }

        let x_hat = vec_scale(radial, 1.0 / radius);
        let y_hat = vec_cross(axis, x_hat);
        let r_mid = radius / wm;

        for m in 0..=narcs {
            let theta = (m as f64) * dtheta;
            let (s, c) = theta.sin_cos();
            cv_grid[2 * m][j] = vec_add(
                center,
                vec_add(vec_scale(x_hat, radius * c), vec_scale(y_hat, radius * s)),
            );
            weights[2 * m][j] = wj;

            if m < narcs {
                let theta_mid = ((m as f64) + 0.5) * dtheta;
                let (sm, cm) = theta_mid.sin_cos();
                cv_grid[2 * m + 1][j] = vec_add(
                    center,
                    vec_add(vec_scale(x_hat, r_mid * cm), vec_scale(y_hat, r_mid * sm)),
                );
                weights[2 * m + 1][j] = wj * wm;
            }
        }
    }

    NurbsSurfacePatch::new(2, prof.degree, u_knots, prof.knots, cv_grid, Some(weights))
}

/// Reject profile curves that cross the revolution axis (opposite radial half-planes),
/// while allowing poles that lie directly on the axis (e.g. sphere/cone endpoints).
fn validate_profile_does_not_cross_axis(
    prof: &NurbsCurve3D,
    axis_origin: [f64; 3],
    axis: [f64; 3],
) -> Result<(), PrimarySurfaceError> {
    let mut ref_radial: Option<[f64; 3]> = None;
    for i in 0..=16 {
        let t = (i as f64) / 16.0;
        let p = prof.eval(t);
        let rel = vec_sub(p, axis_origin);
        let radial = vec_sub(rel, vec_scale(axis, vec_dot(rel, axis)));
        let r = vec_norm(radial);
        if r < crate::tolerances::DIRECTION_TOL {
            continue;
        }
        let r_hat = vec_scale(radial, 1.0 / r);
        match ref_radial {
            None => ref_radial = Some(r_hat),
            Some(ref0) => {
                // Opposite radial direction in the same meridian plane indicates an axis crossing.
                let cos_a = vec_dot(ref0, r_hat);
                let sin_a = vec_norm(vec_cross(ref0, r_hat));
                if cos_a < -0.5 && sin_a < 1e-3 {
                    return Err(PrimarySurfaceError::DegenerateGeometry(
                        "profile curve crosses the revolve axis".into(),
                    ));
                }
            }
        }
    }
    Ok(())
}
