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

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Turn a point about a line; the direction can have any length.
pub(crate) fn rotate_point(
    point: [f64; 3],
    origin: [f64; 3],
    direction: [f64; 3],
    radians: f64,
) -> [f64; 3] {
    let len = dot(direction, direction).sqrt();
    if len <= crate::tolerances::SINGULARITY_TOL {
        return point;
    }
    let k = direction.map(|c| c / len);
    let v = [0, 1, 2].map(|i| point[i] - origin[i]);
    let (s, c) = radians.sin_cos();
    let k_dot_v = dot(k, v);
    let k_cross_v = cross(k, v);
    [0, 1, 2].map(|i| origin[i] + v[i] * c + k_cross_v[i] * s + k[i] * k_dot_v * (1.0 - c))
}

#[cfg(test)]
#[path = "rigid_point_tests.rs"]
mod tests;
