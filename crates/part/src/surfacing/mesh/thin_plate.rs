// SPDX-License-Identifier: GPL-2.0-only
//! The height field with the smallest bending energy through given points (J. Duchon, "Splines
//! minimizing rotation-invariant semi-norms in Sobolev spaces", 1977).

use crate::surfacing::primary_surfaces::basis::solve_linear_system;

/// A thin plate over a plane.
pub(super) struct ThinPlate {
    supports: Vec<[f64; 2]>,
    /// One weight for each support, then the constant and the two slopes of a plane.
    weights: Vec<[f64; 1]>,
    origin: [f64; 2],
    scale: f64,
}

impl ThinPlate {
    /// The plate through each place of `points` at its height.
    ///
    /// Example: `let plate = ThinPlate::through(&[([0.0, 0.0], 1.0), ([1.0, 0.0], 1.0), ([0.0, 1.0], 1.0)])?;`
    pub(super) fn through(points: &[([f64; 2], f64)]) -> Result<Self, String> {
        let (origin, scale) = local_frame(points);
        let local = |at: [f64; 2]| [(at[0] - origin[0]) * scale, (at[1] - origin[1]) * scale];
        let supports: Vec<_> = points.iter().map(|(at, _)| local(*at)).collect();
        let heights = points.iter().map(|(_, height)| [*height]);
        let heights = heights.chain([[0.0]; 3]).collect();
        let weights = solve_linear_system(plate_matrix(&supports), heights).map_err(|_| {
            let count = points.len();
            format!("hole with {count} points around it: two are at one place of its plane")
        })?;
        Ok(Self {
            supports,
            weights,
            origin,
            scale,
        })
    }

    /// The height of the plate at a place.
    ///
    /// Example: `let z = plate.height([0.5, 0.5]);`
    pub(super) fn height(&self, at: [f64; 2]) -> f64 {
        let at = [0, 1].map(|axis| (at[axis] - self.origin[axis]) * self.scale);
        let row = plate_row(&self.supports, at);
        row.iter().zip(&self.weights).map(|(a, [b])| a * b).sum()
    }
}

/// The first place, and the factor that makes the largest distance from it 1. Numbers near 1 keep
/// the matrix accurate for a hole of each size.
fn local_frame(points: &[([f64; 2], f64)]) -> ([f64; 2], f64) {
    let origin = points.first().map_or([0.0; 2], |(at, _)| *at);
    let reach = points.iter().map(|(at, _)| radius(*at, origin));
    (origin, reach.fold(0.0, f64::max).recip())
}

fn radius(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// The bend from one support at a distance: r² ln r.
fn bend(radius: f64) -> f64 {
    if radius == 0.0 {
        return 0.0;
    }
    radius * radius * radius.ln()
}

fn plate_row(supports: &[[f64; 2]], at: [f64; 2]) -> Vec<f64> {
    let bends = supports.iter().map(|support| bend(radius(*support, at)));
    bends.chain([1.0, at[0], at[1]]).collect()
}

/// The last three rows keep the plate from a bend without limit away from the supports.
fn plate_matrix(supports: &[[f64; 2]]) -> Vec<Vec<f64>> {
    let mut rows: Vec<Vec<f64>> = supports.iter().map(|at| plate_row(supports, *at)).collect();
    for column in 0..3 {
        let side = supports.iter().map(|at| [1.0, at[0], at[1]][column]);
        rows.push(side.chain([0.0; 3]).collect());
    }
    rows
}

#[cfg(test)]
#[path = "thin_plate_tests.rs"]
mod tests;
