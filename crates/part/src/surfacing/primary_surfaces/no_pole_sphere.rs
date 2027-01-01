// SPDX-License-Identifier: GPL-2.0-only
//! A sphere of six equal rational patches, as the sides of a cube. No side of a patch is one point,
//! thus the normal and the parameters are good everywhere (#4405).
//!
//! Each patch is exact. A flat rational patch has the stereographic picture of one cube side as its
//! border, and the inverse projection, which is quadratic, puts each of its points on the sphere.

use super::{NurbsSurfacePatch, PrimarySurfaceError};

/// The directions of U, of V, and of the normal of each patch. U x V is the normal.
const SIDES: [[[f64; 3]; 3]; 6] = [
    [X, Y, Z],
    [Y, X, minus(Z)],
    [Y, Z, X],
    [Z, Y, minus(X)],
    [Z, X, Y],
    [X, Z, minus(Y)],
];
const X: [f64; 3] = [1.0, 0.0, 0.0];
const Y: [f64; 3] = [0.0, 1.0, 0.0];
const Z: [f64; 3] = [0.0, 0.0, 1.0];
const DEGREE: usize = 4;
/// The binomial coefficients of the degrees 2 and 4.
const SQUARE: [f64; 3] = [1.0, 2.0, 1.0];
const FOURTH: [f64; 5] = [1.0, 4.0, 6.0, 4.0, 1.0];
/// Half of the angle of the circular arc that a side of the flat patch is.
const HALF_ARC_DEG: f64 = 15.0;

/// A point (x, y, w) of the flat patch, or (x, y, z, w) of the sphere.
type Net<const N: usize, const SIZE: usize> = [[[f64; N]; SIZE]; SIZE];

const fn minus(v: [f64; 3]) -> [f64; 3] {
    [-v[0], -v[1], -v[2]]
}

/// The six patches of a sphere; example: `no_pole_sphere([0.0; 3], 2.5)?.len() == 6`.
///
/// # Errors
/// A center that is not finite, or a radius that is not more than zero.
pub(crate) fn no_pole_sphere(
    center: [f64; 3],
    radius: f64,
) -> Result<Vec<NurbsSurfacePatch>, PrimarySurfaceError> {
    if !(center.iter().all(|part| part.is_finite()) && radius.is_finite() && radius > 0.0) {
        let given = format!("sphere center {center:?} and radius {radius}");
        let expected = "expected finite values and a radius that is more than 0";
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "{given}: {expected}"
        )));
    }
    let net = sphere_net(&flat_net());
    let patch = |side: &[[f64; 3]; 3]| side_patch(&net, side, center, radius);
    SIDES.iter().map(patch).collect()
}

/// The flat patch. Its corners are the pictures of the cube corners, and each side is an arc of the
/// circle with the radius sqrt(2) around a point at the distance 1 on the other side.
fn flat_net() -> Net<3, 3> {
    let corner = (3.0_f64.sqrt() - 1.0) / 2.0;
    let weight = HALF_ARC_DEG.to_radians().cos();
    let side = 2.0_f64.sqrt() - weight;
    let middle = 2.0 * weight - 1.0;
    let sign = [-1.0, 0.0, 1.0];
    std::array::from_fn(|i| {
        std::array::from_fn(|j| match (i, j) {
            (1, 1) => [0.0, 0.0, middle],
            (1, _) | (_, 1) => [side * sign[i], side * sign[j], weight],
            _ => [corner * sign[i], corner * sign[j], 1.0],
        })
    })
}

/// (x, y, w) goes to (2xw, 2yw, w^2 - x^2 - y^2, w^2 + x^2 + y^2).
fn sphere_net(flat: &Net<3, 3>) -> Net<4, 5> {
    let multiply = |a: usize, b: usize| {
        let mut sum = [[0.0; 5]; 5];
        for (i, j, k, l) in index_pairs() {
            let share = SQUARE[i] * SQUARE[j] * SQUARE[k] * SQUARE[l];
            let share = share / (FOURTH[i + k] * FOURTH[j + l]);
            sum[i + k][j + l] += share * flat[i][j][a] * flat[k][l][b];
        }
        sum
    };
    let [xw, yw, xx, yy, ww] =
        [(0, 2), (1, 2), (0, 0), (1, 1), (2, 2)].map(|(a, b)| multiply(a, b));
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            let round = xx[i][j] + yy[i][j];
            let [x, y] = [2.0 * xw[i][j], 2.0 * yw[i][j]];
            [x, y, ww[i][j] - round, ww[i][j] + round]
        })
    })
}

/// Each pair of two control points of the flat net.
fn index_pairs() -> impl Iterator<Item = (usize, usize, usize, usize)> {
    (0..81).map(|n| (n / 27, n / 9 % 3, n / 3 % 3, n % 3))
}

fn side_patch(
    net: &Net<4, 5>,
    side: &[[f64; 3]; 3],
    center: [f64; 3],
    radius: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let place = |[x, y, z, w]: [f64; 4]| {
        let along = |axis: usize| x * side[0][axis] + y * side[1][axis] + z * side[2][axis];
        [0, 1, 2].map(|axis| center[axis] + radius * along(axis) / w)
    };
    let points = net.iter().map(|row| row.map(place).to_vec()).collect();
    let weights = net.iter().map(|row| row.map(|at| at[3]).to_vec()).collect();
    let knots = [[0.0; DEGREE + 1], [1.0; DEGREE + 1]].concat();
    NurbsSurfacePatch::new(DEGREE, DEGREE, knots.clone(), knots, points, Some(weights))
}

#[cfg(test)]
#[path = "no_pole_sphere_tests.rs"]
mod tests;
