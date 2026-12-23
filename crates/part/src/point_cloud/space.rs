// SPDX-License-Identifier: GPL-2.0-only
//! The way between the space of a scan and the space of the model.

use crate::vec3::{cross, dot, norm};

pub(super) const IDENTITY: [f64; 16] = [
    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
];

/// The placement of a scan: first the scale, then the matrix in row order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Placement {
    pub(super) scale: f64,
    pub(super) cells: [f64; 16],
}

impl Placement {
    pub(super) fn to_model(self, point: [f64; 3]) -> [f64; 3] {
        let scaled = point.map(|cell| cell * self.scale);
        std::array::from_fn(|row| dot(self.row(row), scaled) + self.cells[row * 4 + 3])
    }

    /// `None` when the matrix is singular.
    pub(super) fn from_model(self, point: [f64; 3]) -> Option<[f64; 3]> {
        let [a, b, c] = [self.row(0), self.row(1), self.row(2)];
        let volume = dot(a, cross(b, c));
        // Below this ratio the volume is only rounding noise of its terms.
        let noise = f64::EPSILON * norm(a) * norm(b) * norm(c);
        if volume.abs() <= noise || !volume.is_finite() {
            return None;
        }
        let moved: [f64; 3] = std::array::from_fn(|row| point[row] - self.cells[row * 4 + 3]);
        let columns = [cross(b, c), cross(c, a), cross(a, b)];
        let back = |axis: usize| {
            let sum: f64 = (0..3).map(|row| columns[row][axis] * moved[row]).sum();
            sum / volume / self.scale
        };
        Some(std::array::from_fn(back))
    }

    fn row(&self, row: usize) -> [f64; 3] {
        std::array::from_fn(|column| self.cells[row * 4 + column])
    }
}
