// SPDX-License-Identifier: GPL-2.0-only
//! A move that turns and scales a curve about one of its points (#4405).
use crate::{
    feature::rigid_point::rotate_point, surfacing::curve_tools::orthonormal_basis,
    tolerances::SINGULARITY_TOL, vec3,
};

/// Scale and turn about `from`, then move `from` to `to`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Similarity {
    pub(super) from: [f64; 3],
    pub(super) to: [f64; 3],
    /// A unit vector and an angle about it, in radians.
    pub(super) turn: ([f64; 3], f64),
    pub(super) scale: f64,
}

impl Similarity {
    /// Only the move from `from` to `to`.
    pub(super) fn shift(from: [f64; 3], to: [f64; 3]) -> Self {
        let turn = ([0.0, 0.0, 1.0], 0.0);
        Self {
            from,
            to,
            turn,
            scale: 1.0,
        }
    }

    /// The place of `point` after the move.
    pub(super) fn place(&self, point: [f64; 3]) -> [f64; 3] {
        let (axis, angle) = self.turn;
        let turned = rotate_point(point, self.from, axis, angle);
        let offset = vec3::scale(vec3::sub(turned, self.from), self.scale);
        vec3::add(self.to, offset)
    }
}

/// The smallest turn that brings the direction `from` to the direction `to`. Opposite directions
/// have no smallest turn, and then the axis is square to `from`.
pub(super) fn turn_between(from: [f64; 3], to: [f64; 3]) -> ([f64; 3], f64) {
    let across = vec3::cross(from, to);
    let angle = vec3::norm(across).atan2(vec3::dot(from, to));
    let axis = vec3::normalize(across, SINGULARITY_TOL * vec3::norm(from) * vec3::norm(to));
    (axis.unwrap_or_else(|| orthonormal_basis(from).0), angle)
}

#[cfg(test)]
#[path = "similarity_tests.rs"]
mod tests;
