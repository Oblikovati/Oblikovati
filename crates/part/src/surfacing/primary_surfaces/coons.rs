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
    let uc = make_curves_compatible(&[c0.clone(), c1.clone()])?;
    let vc = make_curves_compatible(&[d0.clone(), d1.clone()])?;
    let (bc0, bc1, bd0, bd1) = (&uc[0], &uc[1], &vc[0], &vc[1]);
    validate_corners(bc0, bc1, bd0, bd1)?;
    let xi = greville_abscissae(bc0.control_points.len(), bc0.degree, &bc0.knots);
    let eta = greville_abscissae(bd0.control_points.len(), bd0.degree, &bd0.knots);
    let cv = if [bc0, bc1, bd0, bd1].iter().any(|c| c.weights.is_some()) {
        coons_rational_grid((bc0, bc1), (bd0, bd1), (&xi, &eta))?
    } else {
        coons_polynomial_grid((bc0, bc1), (bd0, bd1), (&xi, &eta))
    };
    let (uk, vk) = (bc0.knots.clone(), bd0.knots.clone());
    NurbsSurfacePatch::new(bc0.degree, bd0.degree, uk, vk, cv, None)
}

fn coons_blend_pt(
    (u, v): (f64, f64),
    (cu0, cu1): ([f64; 3], [f64; 3]),
    (dv0, dv1): ([f64; 3], [f64; 3]),
    corners: [[f64; 3]; 4],
) -> [f64; 3] {
    [0, 1, 2].map(|k| {
        let s1 = (1.0 - v) * cu0[k] + v * cu1[k];
        let s2 = (1.0 - u) * dv0[k] + u * dv1[k];
        let t = (1.0 - u) * (1.0 - v) * corners[0][k]
            + u * (1.0 - v) * corners[1][k]
            + (1.0 - u) * v * corners[2][k]
            + u * v * corners[3][k];
        s1 + s2 - t
    })
}

fn coons_corners(bc0: &NurbsCurve3D, bc1: &NurbsCurve3D) -> [[f64; 3]; 4] {
    [bc0.eval(0.0), bc0.eval(1.0), bc1.eval(0.0), bc1.eval(1.0)]
}

fn coons_polynomial_grid(
    (bc0, bc1): (&NurbsCurve3D, &NurbsCurve3D),
    (bd0, bd1): (&NurbsCurve3D, &NurbsCurve3D),
    (xi, eta): (&[f64], &[f64]),
) -> Vec<Vec<[f64; 3]>> {
    let corners = coons_corners(bc0, bc1);
    (0..xi.len())
        .map(|i| {
            let cu = (bc0.control_points[i], bc1.control_points[i]);
            (0..eta.len())
                .map(|j| {
                    let dv = (bd0.control_points[j], bd1.control_points[j]);
                    coons_blend_pt((xi[i], eta[j]), cu, dv, corners)
                })
                .collect()
        })
        .collect()
}

fn coons_rational_grid(
    (bc0, bc1): (&NurbsCurve3D, &NurbsCurve3D),
    (bd0, bd1): (&NurbsCurve3D, &NurbsCurve3D),
    (xi, eta): (&[f64], &[f64]),
) -> Result<Vec<Vec<[f64; 3]>>, PrimarySurfaceError> {
    let corners = coons_corners(bc0, bc1);
    let samples: Vec<Vec<_>> = xi
        .iter()
        .map(|&u| {
            let cu = (bc0.eval(u), bc1.eval(u));
            eta.iter()
                .map(|&v| coons_blend_pt((u, v), cu, (bd0.eval(v), bd1.eval(v)), corners))
                .collect()
        })
        .collect();
    solve_tensor_grid(&samples, (xi, bc0), (eta, bd0))
}

fn solve_tensor_grid(
    samples: &[Vec<[f64; 3]>],
    (xi, u_ref): (&[f64], &NurbsCurve3D),
    (eta, v_ref): (&[f64], &NurbsCurve3D),
) -> Result<Vec<Vec<[f64; 3]>>, PrimarySurfaceError> {
    let (nu, nv) = (xi.len(), eta.len());
    let mu = collocation_matrix(xi, u_ref.degree, &u_ref.knots);
    let mv = collocation_matrix(eta, v_ref.degree, &v_ref.knots);
    let mut temp = vec![vec![[0.0; 3]; nv]; nu];
    for j in 0..nv {
        let solved = solve_linear_system(mu.clone(), (0..nu).map(|i| samples[i][j]).collect())?;
        for i in 0..nu {
            temp[i][j] = solved[i];
        }
    }
    temp.into_iter()
        .map(|r| solve_linear_system(mv.clone(), r))
        .collect()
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
            return Err(corner_mismatch_err(corner, distance));
        }
    }
    Ok(())
}

fn corner_mismatch_err(corner: &'static str, distance: f64) -> PrimarySurfaceError {
    PrimarySurfaceError::CornerMismatch {
        corner,
        distance,
        tolerance: COONS_CORNER_TOLERANCE,
    }
}
