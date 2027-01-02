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
    square_blended_patch([c0, c1], [d0, d1], &CoonsBlend::BILINEAR)
}

/// How much each point gets from the second boundary of a pair, and from the two surfaces between
/// the pairs.
pub(crate) struct CoonsBlend {
    /// The factors of `t` to `t⁴`, for `c0` to `c1` and for `d0` to `d1`. Their sum is 1.
    pub to_second: [[f64; 4]; 2],
    /// The factors of the surface from `c0` to `c1` and of the one from `d0` to `d1`. The
    /// surface of the corners gets the remainder of 1. The boundaries do not change.
    pub influence: [f64; 2],
}

impl CoonsBlend {
    const BILINEAR: Self = Self {
        to_second: [[1.0, 0.0, 0.0, 0.0]; 2],
        influence: [1.0; 2],
    };

    /// The lowest degree that holds the blend: along U, and along V.
    pub(crate) fn degrees(&self) -> [usize; 2] {
        let of = |factors: [f64; 4]| factors.iter().rposition(|it| *it != 0.0).unwrap_or(0) + 1;
        [of(self.to_second[1]), of(self.to_second[0])]
    }

    fn joined(
        &self,
        is_boundary: bool,
        [between_c, between_d, corners]: [[f64; 3]; 3],
    ) -> [f64; 3] {
        if is_boundary || self.influence == [1.0; 2] {
            return [0, 1, 2].map(|k| between_c[k] + between_d[k] - corners[k]);
        }
        let [first, second] = self.influence;
        let rest = 1.0 - first - second;
        [0, 1, 2].map(|k| first * between_c[k] + second * between_d[k] + rest * corners[k])
    }
}

/// The control values on `knots` of the polynomial without a constant part. Each one is the value
/// of its polar form at the knots of the control point.
fn polar_values(factors: [f64; 4], degree: usize, knots: &[f64], greville: &[f64]) -> Vec<f64> {
    if factors == CoonsBlend::BILINEAR.to_second[0] {
        return greville.to_vec();
    }
    let value = |at: usize| {
        let sums = mean_products(&knots[at + 1..=at + degree]);
        factors.iter().zip(sums).map(|(a, b)| a * b).sum()
    };
    (0..greville.len()).map(value).collect()
}

/// The means of the products of one to four different values of `knots`.
fn mean_products(knots: &[f64]) -> [f64; 4] {
    let mut sums = [1.0, 0.0, 0.0, 0.0, 0.0];
    for &knot in knots {
        for size in (1..5).rev() {
            sums[size] += sums[size - 1] * knot;
        }
    }
    let mut count = 1.0;
    [1, 2, 3, 4].map(|size: usize| {
        if size > knots.len() {
            return 0.0;
        }
        count *= (knots.len() + 1 - size) as f64 / size as f64;
        sums[size] / count
    })
}

/// As [`square_coons_patch`], with the weights and the influence of `blend`. The degree of the
/// boundaries must hold the blend.
pub(crate) fn square_blended_patch(
    [c0, c1]: [&NurbsCurve3D; 2],
    [d0, d1]: [&NurbsCurve3D; 2],
    blend: &CoonsBlend,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let uc = make_curves_compatible(&[c0.clone(), c1.clone()])?;
    let vc = make_curves_compatible(&[d0.clone(), d1.clone()])?;
    let (bc0, bc1, bd0, bd1) = (&uc[0], &uc[1], &vc[0], &vc[1]);
    validate_corners(bc0, bc1, bd0, bd1)?;
    require_degrees(blend, [bc0.degree, bd0.degree])?;
    let xi = greville_abscissae(bc0.control_points.len(), bc0.degree, &bc0.knots);
    let eta = greville_abscissae(bd0.control_points.len(), bd0.degree, &bd0.knots);
    let cv = if [bc0, bc1, bd0, bd1].iter().any(|c| c.weights.is_some()) {
        coons_rational_grid((bc0, bc1), (bd0, bd1), (&xi, &eta), blend)?
    } else {
        coons_polynomial_grid((bc0, bc1), (bd0, bd1), (&xi, &eta), blend)
    };
    let (uk, vk) = (bc0.knots.clone(), bd0.knots.clone());
    NurbsSurfacePatch::new(bc0.degree, bd0.degree, uk, vk, cv, None)
}

fn require_degrees(blend: &CoonsBlend, degrees: [usize; 2]) -> Result<(), PrimarySurfaceError> {
    let needed = blend.degrees();
    match needed.iter().zip(degrees).all(|(least, own)| *least <= own) {
        true => Ok(()),
        false => Err(PrimarySurfaceError::InvalidInput(format!(
            "degrees {degrees:?} of the boundaries: the blend needs {needed:?}"
        ))),
    }
}

/// `to_d1` and `to_c1` are the shares of the second boundaries of the two pairs.
fn coons_blend_pt(
    (to_d1, to_c1): (f64, f64),
    (cu0, cu1): ([f64; 3], [f64; 3]),
    (dv0, dv1): ([f64; 3], [f64; 3]),
    corners: [[f64; 3]; 4],
) -> [[f64; 3]; 3] {
    let between_c = [0, 1, 2].map(|k| (1.0 - to_c1) * cu0[k] + to_c1 * cu1[k]);
    let between_d = [0, 1, 2].map(|k| (1.0 - to_d1) * dv0[k] + to_d1 * dv1[k]);
    let flat = [0, 1, 2].map(|k| {
        (1.0 - to_d1) * (1.0 - to_c1) * corners[0][k]
            + to_d1 * (1.0 - to_c1) * corners[1][k]
            + (1.0 - to_d1) * to_c1 * corners[2][k]
            + to_d1 * to_c1 * corners[3][k]
    });
    [between_c, between_d, flat]
}

/// Call `point` for each place of the grid, and tell if it is on a boundary.
fn grid_of(
    (nu, nv): (usize, usize),
    point: impl Fn(usize, usize, bool) -> [f64; 3],
) -> Vec<Vec<[f64; 3]>> {
    let is_end = |at: usize, count: usize| at == 0 || at + 1 == count;
    (0..nu)
        .map(|i| {
            (0..nv)
                .map(|j| point(i, j, is_end(i, nu) || is_end(j, nv)))
                .collect()
        })
        .collect()
}

fn coons_corners(bc0: &NurbsCurve3D, bc1: &NurbsCurve3D) -> [[f64; 3]; 4] {
    [bc0.eval(0.0), bc0.eval(1.0), bc1.eval(0.0), bc1.eval(1.0)]
}

fn coons_polynomial_grid(
    (bc0, bc1): (&NurbsCurve3D, &NurbsCurve3D),
    (bd0, bd1): (&NurbsCurve3D, &NurbsCurve3D),
    (xi, eta): (&[f64], &[f64]),
    blend: &CoonsBlend,
) -> Vec<Vec<[f64; 3]>> {
    let corners = coons_corners(bc0, bc1);
    let [to_c1, to_d1] = blend.to_second;
    let to_c1 = polar_values(to_c1, bd0.degree, &bd0.knots, eta);
    let to_d1 = polar_values(to_d1, bc0.degree, &bc0.knots, xi);
    grid_of((xi.len(), eta.len()), |i, j, is_boundary| {
        let cu = (bc0.control_points[i], bc1.control_points[i]);
        let dv = (bd0.control_points[j], bd1.control_points[j]);
        blend.joined(
            is_boundary,
            coons_blend_pt((to_d1[i], to_c1[j]), cu, dv, corners),
        )
    })
}

fn coons_rational_grid(
    (bc0, bc1): (&NurbsCurve3D, &NurbsCurve3D),
    (bd0, bd1): (&NurbsCurve3D, &NurbsCurve3D),
    (xi, eta): (&[f64], &[f64]),
    blend: &CoonsBlend,
) -> Result<Vec<Vec<[f64; 3]>>, PrimarySurfaceError> {
    let corners = coons_corners(bc0, bc1);
    let share = |[a, b, c, d]: [f64; 4], at: f64| at * (a + at * (b + at * (c + at * d)));
    let samples = grid_of((xi.len(), eta.len()), |i, j, is_boundary| {
        let (u, v) = (xi[i], eta[j]);
        let shares = (share(blend.to_second[1], u), share(blend.to_second[0], v));
        let (cu, dv) = ((bc0.eval(u), bc1.eval(u)), (bd0.eval(v), bd1.eval(v)));
        blend.joined(is_boundary, coons_blend_pt(shares, cu, dv, corners))
    });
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
