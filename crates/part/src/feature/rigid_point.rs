// SPDX-License-Identifier: GPL-2.0-only
//! The place of a point after a rigid motion.
use super::move_body::ResolvedBodyMotion;
use crate::{
    tolerances::DIRECTION_TOL,
    vec3::{dot, norm, sub},
};

impl ResolvedBodyMotion {
    /// The motion of an occurrence that follows the circle of `base` and keeps its direction.
    /// A base on the axis has no circle, thus the occurrence turns; otherwise it would stay on its
    /// source.
    pub(crate) fn without_turn(&self, base: [f64; 3]) -> Self {
        let step = sub(self.moved(base), base);
        match norm(step) < DIRECTION_TOL {
            true => *self,
            false => Self::Translation(step),
        }
    }

    /// Move a point. Example: `ResolvedBodyMotion::Translation([1.0, 0.0, 0.0]).moved([0.0; 3])`.
    pub(crate) fn moved(&self, point: [f64; 3]) -> [f64; 3] {
        match *self {
            Self::Translation(step) => std::array::from_fn(|i| point[i] + step[i]),
            Self::Rotation {
                origin,
                direction,
                radians,
            } => rotate_point(point, origin, direction, radians),
            Self::Reflection { origin, normal } => reflected_point(point, origin, normal),
        }
    }
}

/// Reflect a point in the plane through `origin`; the normal can have any length.
pub(crate) fn reflected_point(point: [f64; 3], origin: [f64; 3], normal: [f64; 3]) -> [f64; 3] {
    let offset = [0, 1, 2].map(|axis| point[axis] - origin[axis]);
    let scale = 2.0 * dot(offset, normal) / dot(normal, normal);
    [0, 1, 2].map(|axis| point[axis] - scale * normal[axis])
}

/// Turn a point about a line; the direction can have any length.
pub(crate) fn rotate_point(
    point: [f64; 3],
    origin: [f64; 3],
    direction: [f64; 3],
    radians: f64,
) -> [f64; 3] {
    let len = (direction[0].powi(2) + direction[1].powi(2) + direction[2].powi(2)).sqrt();
    if len <= crate::tolerances::SINGULARITY_TOL {
        return point;
    }
    let k = [direction[0] / len, direction[1] / len, direction[2] / len];
    let v = [
        point[0] - origin[0],
        point[1] - origin[1],
        point[2] - origin[2],
    ];
    let (s, c) = radians.sin_cos();
    let k_dot_v = k[0] * v[0] + k[1] * v[1] + k[2] * v[2];
    let k_cross_v = [
        k[1] * v[2] - k[2] * v[1],
        k[2] * v[0] - k[0] * v[2],
        k[0] * v[1] - k[1] * v[0],
    ];
    [
        origin[0] + v[0] * c + k_cross_v[0] * s + k[0] * k_dot_v * (1.0 - c),
        origin[1] + v[1] * c + k_cross_v[1] * s + k[1] * k_dot_v * (1.0 - c),
        origin[2] + v[2] * c + k_cross_v[2] * s + k[2] * k_dot_v * (1.0 - c),
    ]
}

#[cfg(test)]
#[path = "rigid_point_tests.rs"]
mod tests;
