// SPDX-License-Identifier: GPL-2.0-only
//! Bilinearly blended Coons patch (`square-surface`) from 4 boundary curves with strict
//! corner closure validation and exact boundary interpolation (#4251).

use super::{
    NurbsSurfacePatch, PrimarySurfaceError,
    basis::{collocation_matrix, greville_abscissae, solve_linear_system},
    make_curves_compatible, vec_add, vec_cross, vec_dist, vec_dot, vec_normalize, vec_scale,
    vec_sub,
};
use crate::surfacing::{ContinuityOrder, SurfaceBoundaryEdge, curves::NurbsCurve3D};
use serde::{Deserialize, Serialize};

/// Maximum allowed 3D gap between adjacent boundary curve endpoints at any of the 4 corners.
pub const COONS_CORNER_TOLERANCE: f64 = 1e-6;

/// Boundary specification for Alias Square surface parity (2, 3, or 4 boundary curves with
/// per-edge continuity orders, #4251).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SquareBoundarySpec {
    /// 2, 3, or 4 boundary curves:
    /// - 4 curves: `[c0 (v=0), c1 (v=1), d0 (u=0), d1 (u=1)]`
    /// - 3 curves: `[c0, c1, d0]` (auto-closes `d1`), `[c0, c1, d1]` (auto-closes `d0`),
    ///   or sequential chain `[e0, e1, e2]` (auto-closes 4th edge / degenerate apex)
    /// - 2 curves: `[c0, c1]` opposing boundaries (auto-connected by linear chords `d0`, `d1`)
    pub curves: Vec<NurbsCurve3D>,
    /// Per-edge continuity targets `[c0, c1, d0, d1]`.
    pub continuities: [ContinuityOrder; 4],
}

/// Construct a Square (Coons) NURBS patch from 2, 3, or 4 boundary curves (`SquareBoundarySpec`).
///
/// Example:
/// ```ignore
/// let spec = SquareBoundarySpec {
///     curves: vec![c0, c1, d0],
///     continuities: [ContinuityOrder::G0Position; 4],
/// };
/// let patch = square_patch_from_boundaries(&spec)?;
/// ```ignore
pub fn square_patch_from_boundaries(
    spec: &SquareBoundarySpec,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    match spec.curves.len() {
        4 => square_coons_patch(
            &spec.curves[0],
            &spec.curves[1],
            &spec.curves[2],
            &spec.curves[3],
        )
        .or_else(|direct_err| {
            build_sequential_four_boundary_square(
                &spec.curves[0],
                &spec.curves[1],
                &spec.curves[2],
                &spec.curves[3],
            )
            .map_err(|_| direct_err)
        }),
        3 => build_three_boundary_square(&spec.curves[0], &spec.curves[1], &spec.curves[2]),
        2 => {
            let c0 = spec.curves[0].normalized_domain();
            let c1 = spec.curves[1].normalized_domain();
            let d0 = NurbsCurve3D::line(c0.eval(0.0), c1.eval(0.0));
            let d1 = NurbsCurve3D::line(c0.eval(1.0), c1.eval(1.0));
            square_coons_patch(&c0, &c1, &d0, &d1)
        }
        n => Err(PrimarySurfaceError::InvalidInput(format!(
            "square_patch_from_boundaries requires 2, 3, or 4 boundary curves, got {n}"
        ))),
    }
}

fn build_three_boundary_square(
    a: &NurbsCurve3D,
    b: &NurbsCurve3D,
    c: &NurbsCurve3D,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let ca = a.normalized_domain();
    let cb = b.normalized_domain();
    let cc = c.normalized_domain();
    let tol = COONS_CORNER_TOLERANCE;

    // Pattern 1: `[c0, c1, d0]` where `cc` connects `ca(0)` to `cb(0)`.
    if vec_dist(ca.eval(0.0), cc.eval(0.0)) <= tol && vec_dist(cb.eval(0.0), cc.eval(1.0)) <= tol {
        let d1 = NurbsCurve3D::line(ca.eval(1.0), cb.eval(1.0));
        return square_coons_patch(&ca, &cb, &cc, &d1);
    }
    if vec_dist(ca.eval(0.0), cc.eval(1.0)) <= tol && vec_dist(cb.eval(0.0), cc.eval(0.0)) <= tol {
        let d0 = reverse_curve(&cc);
        let d1 = NurbsCurve3D::line(ca.eval(1.0), cb.eval(1.0));
        return square_coons_patch(&ca, &cb, &d0, &d1);
    }

    // Pattern 2: `[c0, c1, d1]` where `cc` connects `ca(1)` to `cb(1)`.
    if vec_dist(ca.eval(1.0), cc.eval(0.0)) <= tol && vec_dist(cb.eval(1.0), cc.eval(1.0)) <= tol {
        let d0 = NurbsCurve3D::line(ca.eval(0.0), cb.eval(0.0));
        return square_coons_patch(&ca, &cb, &d0, &cc);
    }
    if vec_dist(ca.eval(1.0), cc.eval(1.0)) <= tol && vec_dist(cb.eval(1.0), cc.eval(0.0)) <= tol {
        let d0 = NurbsCurve3D::line(ca.eval(0.0), cb.eval(0.0));
        let d1 = reverse_curve(&cc);
        return square_coons_patch(&ca, &cb, &d0, &d1);
    }

    // Pattern 3: sequential chain `ca -> cb -> cc` (open 3-sided or closed triangle).
    if vec_dist(ca.eval(1.0), cb.eval(0.0)) <= tol && vec_dist(cb.eval(1.0), cc.eval(0.0)) <= tol {
        let c1 = reverse_curve(&cc);
        let d0 = NurbsCurve3D::line(ca.eval(0.0), cc.eval(1.0));
        return square_coons_patch(&ca, &c1, &d0, &cb);
    }

    // Fallback: close `ca(1) -> cb(1)` and let `square_coons_patch` report exact CornerMismatch.
    let d1 = NurbsCurve3D::line(ca.eval(1.0), cb.eval(1.0));
    square_coons_patch(&ca, &cb, &cc, &d1)
}

fn reverse_curve(curve: &NurbsCurve3D) -> NurbsCurve3D {
    let mut control_points = curve.control_points.clone();
    control_points.reverse();
    let weights = curve.weights.as_ref().map(|ws| {
        let mut r = ws.clone();
        r.reverse();
        r
    });
    let (t_min, t_max) = curve.domain();
    let knots: Vec<f64> = curve
        .knots
        .iter()
        .rev()
        .map(|&k| t_min + t_max - k)
        .collect();
    NurbsCurve3D {
        degree: curve.degree,
        control_points,
        weights,
        knots,
        periodic: curve.periodic,
    }
}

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

/// Auto-orient a sequential 4-edge loop `[e0, e1, e2, e3]` into `[c0, c1, d0, d1]`.
fn build_sequential_four_boundary_square(
    e0: &NurbsCurve3D,
    e1: &NurbsCurve3D,
    e2: &NurbsCurve3D,
    e3: &NurbsCurve3D,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let c0 = e0.normalized_domain();
    let p10 = c0.eval(1.0);
    let p00 = c0.eval(0.0);
    let tol = COONS_CORNER_TOLERANCE;

    let orient_from = |c: &NurbsCurve3D, start: [f64; 3]| -> Option<NurbsCurve3D> {
        let n = c.normalized_domain();
        if vec_dist(n.eval(0.0), start) <= tol {
            Some(n)
        } else if vec_dist(n.eval(1.0), start) <= tol {
            Some(reverse_curve(&n))
        } else {
            None
        }
    };

    // Case A: e0 (c0) -> e1 (d1) -> e2 (c1 reversed) -> e3 (d0 reversed).
    if let Some(d1) = orient_from(e1, p10)
        && let Some(c1_rev) = orient_from(e2, d1.eval(1.0))
        && let Some(d0_rev) = orient_from(e3, c1_rev.eval(1.0))
        && vec_dist(d0_rev.eval(1.0), p00) <= tol
    {
        return square_coons_patch(&c0, &reverse_curve(&c1_rev), &reverse_curve(&d0_rev), &d1);
    }

    // Case B: e0 (c0) -> e1 (d0) -> e2 (c1) -> e3 (d1 reversed).
    if let Some(d0) = orient_from(e1, p00)
        && let Some(c1) = orient_from(e2, d0.eval(1.0))
        && let Some(d1_rev) = orient_from(e3, c1.eval(1.0))
        && vec_dist(d1_rev.eval(1.0), p10) <= tol
    {
        return square_coons_patch(&c0, &c1, &d0, &reverse_curve(&d1_rev));
    }

    Err(PrimarySurfaceError::InvalidInput(
        "four boundary curves do not form a closed loop".into(),
    ))
}

/// Rotate the first interior cross-boundary CV row along `edge` by `angle_deg` degrees about the
/// boundary tangent direction, tilting the surface departure angle relative to the adjacent tangent plane.
pub fn apply_boundary_tangent_angle(
    patch: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    angle_deg: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    if !angle_deg.is_finite() {
        return Err(PrimarySurfaceError::InvalidInput(
            "tangent angle must be finite".into(),
        ));
    }
    let rad = angle_deg.to_radians();
    let (sin_a, cos_a) = rad.sin_cos();
    let mut grid = patch.cv_grid.clone();
    let nu = patch.poles_u();
    let nv = patch.poles_v();

    let rotate_row = |p_edge: [f64; 3], p_adj: [f64; 3], axis: [f64; 3]| -> [f64; 3] {
        let v = vec_sub(p_adj, p_edge);
        let term1 = vec_scale(v, cos_a);
        let term2 = vec_scale(vec_cross(axis, v), sin_a);
        let term3 = vec_scale(axis, vec_dot(axis, v) * (1.0 - cos_a));
        vec_add(p_edge, vec_add(term1, vec_add(term2, term3)))
    };

    match edge {
        SurfaceBoundaryEdge::UMin | SurfaceBoundaryEdge::UMax => {
            let (i_edge, i_adj) = if matches!(edge, SurfaceBoundaryEdge::UMin) {
                (0, 1)
            } else {
                (nu - 1, nu - 2)
            };
            for (j, slot) in grid[i_adj].iter_mut().enumerate().take(nv) {
                let j0 = j.saturating_sub(1);
                let j1 = (j + 1).min(nv - 1);
                let tan = vec_normalize(vec_sub(
                    patch.cv_grid[i_edge][j1],
                    patch.cv_grid[i_edge][j0],
                ))
                .unwrap_or([0.0, 1.0, 0.0]);
                *slot = rotate_row(patch.cv_grid[i_edge][j], patch.cv_grid[i_adj][j], tan);
            }
        }
        SurfaceBoundaryEdge::VMin | SurfaceBoundaryEdge::VMax => {
            let (j_edge, j_adj) = if matches!(edge, SurfaceBoundaryEdge::VMin) {
                (0, 1)
            } else {
                (nv - 1, nv - 2)
            };
            for (i, row) in grid.iter_mut().enumerate().take(nu) {
                let i0 = i.saturating_sub(1);
                let i1 = (i + 1).min(nu - 1);
                let tan = vec_normalize(vec_sub(
                    patch.cv_grid[i1][j_edge],
                    patch.cv_grid[i0][j_edge],
                ))
                .unwrap_or([1.0, 0.0, 0.0]);
                row[j_adj] = rotate_row(patch.cv_grid[i][j_edge], patch.cv_grid[i][j_adj], tan);
            }
        }
    }

    NurbsSurfacePatch::new(
        patch.u_degree,
        patch.v_degree,
        patch.u_knots.clone(),
        patch.v_knots.clone(),
        grid,
        patch.weights.clone(),
    )
}
