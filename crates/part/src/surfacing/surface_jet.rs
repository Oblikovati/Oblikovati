// SPDX-License-Identifier: GPL-2.0-only
//! The exact derivatives of a surface at one point, and the curvature of its sections there (#4405).

use super::{curves_math::basis_funs_ders, primary_surfaces::NurbsSurfacePatch};
use crate::{
    tolerances::SQUARED_SOLVER_TOL,
    vec3::{add, cross, dot, normalize, scale, sub},
};

/// The highest derivative that the rate of the curvature needs.
const ORDER: usize = 3;
const BINOMIAL: [[f64; ORDER + 1]; ORDER + 1] = [
    [1.0, 0.0, 0.0, 0.0],
    [1.0, 1.0, 0.0, 0.0],
    [1.0, 2.0, 1.0, 0.0],
    [1.0, 3.0, 3.0, 1.0],
];

/// A value for each number of steps in U (first index) and in V.
type Partials<T> = [[T; ORDER + 1]; ORDER + 1];

/// The derivatives of a surface at one point, by the number of steps in V: `second[1]` is the
/// mixed derivative, and `third[1]` is two times in U and one time in V.
pub(crate) struct SurfaceJet {
    pub(crate) first: [[f64; 3]; 2],
    pub(crate) second: [[f64; 3]; 3],
    pub(crate) third: [[f64; 3]; 4],
}

/// The change of the normal curvature for each centimeter in `direction`, on the section of the
/// surface with the plane of `normal` and `direction`. Both are unit vectors. `None` for a point
/// where the surface has no tangent plane.
///
/// Example: `section_curvature_rate(&jet, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0])`.
pub(crate) fn section_curvature_rate(
    jet: &SurfaceJet,
    normal: [f64; 3],
    direction: [f64; 3],
) -> Option<f64> {
    let along = parameters_of(jet.first, direction)?;
    let bend = jet.second_along(along, along);
    // The section stays in its plane, thus the second derivative has no part in the surface.
    let turn = parameters_of(jet.first, scale(bend, -1.0))?;
    let mixed = scale(jet.second_along(along, turn), 3.0);
    Some(dot(normal, add(jet.third_along(along), mixed)))
}

/// The normal curvature (1/cm) of the surface in `direction`, positive to the side of `normal`.
///
/// Example: `section_curvature(&jet, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0])`.
pub(crate) fn section_curvature(
    jet: &SurfaceJet,
    normal: [f64; 3],
    direction: [f64; 3],
) -> Option<f64> {
    let along = parameters_of(jet.first, direction)?;
    Some(dot(normal, jet.second_along(along, along)))
}

impl SurfaceJet {
    /// The derivatives of `patch` at `(u, v)`.
    ///
    /// Example: `let jet = SurfaceJet::of_patch(&patch, [0.5, 0.5]);`
    pub(crate) fn of_patch(patch: &NurbsSurfacePatch, uv: [f64; 2]) -> Self {
        let s = without_weights(&weighted_partials(patch, uv));
        Self {
            first: [s[1][0], s[0][1]],
            second: [s[2][0], s[1][1], s[0][2]],
            third: [s[3][0], s[2][1], s[1][2], s[0][3]],
        }
    }

    /// The unit normal, or `None` where the surface has no tangent plane.
    ///
    /// Example: `let up = jet.normal()?;`
    pub(crate) fn normal(&self) -> Option<[f64; 3]> {
        let normal = cross(self.first[0], self.first[1]);
        normalize(normal, SQUARED_SOLVER_TOL.sqrt())
    }

    /// The second derivative with one step in each of two directions of the parameters.
    fn second_along(&self, [a, b]: [f64; 2], [c, d]: [f64; 2]) -> [f64; 3] {
        let [uu, uv, vv] = self.second;
        sum([scale(uu, a * c), scale(uv, a * d + b * c), scale(vv, b * d)])
    }

    /// The third derivative with three steps in one direction of the parameters.
    fn third_along(&self, [a, b]: [f64; 2]) -> [f64; 3] {
        let [uuu, uuv, uvv, vvv] = self.third;
        sum([
            scale(uuu, a * a * a),
            scale(uuv, 3.0 * a * a * b),
            scale(uvv, 3.0 * a * b * b),
            scale(vvv, b * b * b),
        ])
    }
}

fn sum<const N: usize>(parts: [[f64; 3]; N]) -> [f64; 3] {
    parts.into_iter().fold([0.0; 3], add)
}

/// The steps in U and V that go along `v`, without its part away from the surface.
fn parameters_of([du, dv]: [[f64; 3]; 2], v: [f64; 3]) -> Option<[f64; 2]> {
    let normal = cross(du, dv);
    let area = dot(normal, normal);
    if !area.is_finite() || area <= SQUARED_SOLVER_TOL {
        return None;
    }
    let part = |first, second| dot(cross(first, second), normal) / area;
    Some([part(v, dv), part(du, v)])
}

/// The derivatives of the weighted points and of the weights.
fn weighted_partials(patch: &NurbsSurfacePatch, [u, v]: [f64; 2]) -> Partials<([f64; 3], f64)> {
    let (u, v, row, column) = patch.clamped_spans(u, v);
    let along_u = basis_funs_ders(row, u, patch.u_degree, ORDER, &patch.u_knots);
    let along_v = basis_funs_ders(column, v, patch.v_degree, ORDER, &patch.v_knots);
    let (row, column) = (row - patch.u_degree, column - patch.v_degree);
    let mut partials = Partials::default();
    for (k, l) in orders() {
        for (i, a) in along_u[k].iter().enumerate() {
            for (j, b) in along_v[l].iter().enumerate() {
                let (iu, iv) = (row + i, column + j);
                let share = a * b * patch.weights.as_ref().map_or(1.0, |all| all[iu][iv]);
                let (point, weight) = &mut partials[k][l];
                *point = add(*point, scale(patch.cv_grid[iu][iv], share));
                *weight += share;
            }
        }
    }
    partials
}

/// The number of steps in U and V of each derivative that a jet has.
fn orders() -> impl Iterator<Item = (usize, usize)> {
    (0..=ORDER).flat_map(|k| (0..=ORDER - k).map(move |l| (k, l)))
}

/// The derivatives of the surface itself (Piegl and Tiller, equation 4.20).
fn without_weights(weighted: &Partials<([f64; 3], f64)>) -> Partials<[f64; 3]> {
    let mut surface = Partials::default();
    for (k, l) in orders() {
        let mut value = weighted[k][l].0;
        for (i, j) in (0..=k).flat_map(|i| (0..=l).map(move |j| (i, j))).skip(1) {
            let share = BINOMIAL[k][i] * BINOMIAL[l][j] * weighted[i][j].1;
            value = sub(value, scale(surface[k - i][l - j], share));
        }
        surface[k][l] = scale(value, weighted[0][0].1.recip());
    }
    surface
}

#[cfg(test)]
#[path = "surface_jet_tests.rs"]
mod tests;
