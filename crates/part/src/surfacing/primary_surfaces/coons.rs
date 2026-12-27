// SPDX-License-Identifier: GPL-2.0-only
//! Bilinearly blended Coons patch (`square-surface`) from 4 boundary curves with strict
//! corner closure validation and exact boundary interpolation (#4251).

use super::{
    NurbsSurfacePatch, PrimarySurfaceError,
    basis::{collocation_matrix, greville_abscissae, solve_linear_system},
    make_curves_compatible, vec_dist,
};
use crate::surfacing::curves::NurbsCurve3D;

/// Maximum allowed 3D gap between adjacent boundary curve endpoints at any of the 4 corners.
pub const COONS_CORNER_TOLERANCE: f64 = 1e-6;

/// Construct a bilinearly blended Coons patch from 4 boundary curves:
/// - `c0(u)`: bottom boundary at `v = 0`
/// - `c1(u)`: top boundary at `v = 1`
/// - `d0(v)`: left boundary at `u = 0`
/// - `d1(v)`: right boundary at `u = 1`
///
/// Validates corner closure within `1e-6` at all 4 corners (`(0,0)`, `(1,0)`, `(0,1)`, `(1,1)`),
/// returning `PrimarySurfaceError::CornerMismatch` if any corner fails to close.
///
/// Example:
/// ```ignore
/// let patch = square_coons_patch(&c0, &c1, &d0, &d1)?;
/// ```ignore
pub fn square_coons_patch(
    c0: &NurbsCurve3D,
    c1: &NurbsCurve3D,
    d0: &NurbsCurve3D,
    d1: &NurbsCurve3D,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let u_curves = make_curves_compatible(&[c0.clone(), c1.clone()])?;
    let v_curves = make_curves_compatible(&[d0.clone(), d1.clone()])?;
    let (bc0, bc1) = (&u_curves[0], &u_curves[1]);
    let (bd0, bd1) = (&v_curves[0], &v_curves[1]);

    validate_corners(bc0, bc1, bd0, bd1)?;

    let u_degree = bc0.degree;
    let v_degree = bd0.degree;
    let u_knots = bc0.knots.clone();
    let v_knots = bd0.knots.clone();
    let nu = bc0.control_points.len();
    let nv = bd0.control_points.len();

    let xi = greville_abscissae(nu, u_degree, &u_knots);
    let eta = greville_abscissae(nv, v_degree, &v_knots);

    let any_rational = bc0.weights.is_some()
        || bc1.weights.is_some()
        || bd0.weights.is_some()
        || bd1.weights.is_some();

    if !any_rational {
        let p00 = bc0.eval(0.0);
        let p10 = bc0.eval(1.0);
        let p01 = bc1.eval(0.0);
        let p11 = bc1.eval(1.0);
        let mut cv_grid = vec![vec![[0.0; 3]; nv]; nu];
        for i in 0..nu {
            let ui = xi[i];
            for j in 0..nv {
                let vj = eta[j];
                let mut pt = [0.0; 3];
                for k in 0..3 {
                    let ruled_v =
                        (1.0 - vj) * bc0.control_points[i][k] + vj * bc1.control_points[i][k];
                    let ruled_u =
                        (1.0 - ui) * bd0.control_points[j][k] + ui * bd1.control_points[j][k];
                    let bilinear = (1.0 - ui) * (1.0 - vj) * p00[k]
                        + ui * (1.0 - vj) * p10[k]
                        + (1.0 - ui) * vj * p01[k]
                        + ui * vj * p11[k];
                    pt[k] = ruled_v + ruled_u - bilinear;
                }
                cv_grid[i][j] = pt;
            }
        }
        return NurbsSurfacePatch::new(u_degree, v_degree, u_knots, v_knots, cv_grid, None);
    }

    // Rational boundary fallback: interpolate the exact Coons surface at Greville parameters.
    let p00 = bc0.eval(0.0);
    let p10 = bc0.eval(1.0);
    let p01 = bc1.eval(0.0);
    let p11 = bc1.eval(1.0);
    let mut samples = vec![vec![[0.0; 3]; nv]; nu];
    for i in 0..nu {
        let u = xi[i];
        let cu0 = bc0.eval(u);
        let cu1 = bc1.eval(u);
        for j in 0..nv {
            let v = eta[j];
            let dv0 = bd0.eval(v);
            let dv1 = bd1.eval(v);
            for k in 0..3 {
                let s1 = (1.0 - v) * cu0[k] + v * cu1[k];
                let s2 = (1.0 - u) * dv0[k] + u * dv1[k];
                let t = (1.0 - u) * (1.0 - v) * p00[k]
                    + u * (1.0 - v) * p10[k]
                    + (1.0 - u) * v * p01[k]
                    + u * v * p11[k];
                samples[i][j][k] = s1 + s2 - t;
            }
        }
    }
    let mat_u = collocation_matrix(&xi, u_degree, &u_knots);
    let mat_v = collocation_matrix(&eta, v_degree, &v_knots);
    let mut temp = vec![vec![[0.0; 3]; nv]; nu];
    for j in 0..nv {
        let col_rhs: Vec<[f64; 3]> = (0..nu).map(|i| samples[i][j]).collect();
        let solved = solve_linear_system(mat_u.clone(), col_rhs)?;
        for i in 0..nu {
            temp[i][j] = solved[i];
        }
    }
    let mut cv_grid = vec![vec![[0.0; 3]; nv]; nu];
    for i in 0..nu {
        cv_grid[i] = solve_linear_system(mat_v.clone(), temp[i].clone())?;
    }
    NurbsSurfacePatch::new(u_degree, v_degree, u_knots, v_knots, cv_grid, None)
}

fn validate_corners(
    c0: &NurbsCurve3D,
    c1: &NurbsCurve3D,
    d0: &NurbsCurve3D,
    d1: &NurbsCurve3D,
) -> Result<(), PrimarySurfaceError> {
    let checks = [
        ("(u=0, v=0)", c0.eval(0.0), d0.eval(0.0)),
        ("(u=1, v=0)", c0.eval(1.0), d1.eval(0.0)),
        ("(u=0, v=1)", c1.eval(0.0), d0.eval(1.0)),
        ("(u=1, v=1)", c1.eval(1.0), d1.eval(1.0)),
    ];
    for (corner, a, b) in checks {
        let distance = vec_dist(a, b);
        if distance > COONS_CORNER_TOLERANCE {
            return Err(PrimarySurfaceError::CornerMismatch {
                corner,
                distance,
                tolerance: COONS_CORNER_TOLERANCE,
            });
        }
    }
    Ok(())
}
