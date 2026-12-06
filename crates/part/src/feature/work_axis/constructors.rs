// SPDX-License-Identifier: GPL-2.0-only
//! Analytic work-axis line constructors from planes, points, and reference axes (#3918).
use super::{WorkAxisError, WorkAxisLine, require_axis_origin};
use crate::sketch::{SketchError, SketchPlane};

const PARALLEL_PLANE_EPSILON: f64 = 1e-12;
const POINT_ON_AXIS_EPSILON: f64 = 1e-9;

impl WorkAxisLine {
    /// Compute the exact intersection line of two non-parallel planes.
    /// Example: `WorkAxisLine::plane_intersection(SketchPlane::xy(), SketchPlane::xz())?`.
    pub fn plane_intersection(
        first: SketchPlane,
        second: SketchPlane,
    ) -> Result<Self, WorkAxisError> {
        let n1 = first.normal();
        let n2 = second.normal();
        let dir = cross(n1, n2);
        let denom = dot(dir, dir);
        if !denom.is_finite() || denom <= PARALLEL_PLANE_EPSILON {
            return Err(WorkAxisError::Direction {
                direction: dir,
                cause: SketchError::Definition(
                    "plane intersection: expected two non-parallel planes".into(),
                ),
            });
        }
        let d1 = dot(n1, first.recipe().origin);
        let d2 = dot(n2, second.recipe().origin);
        let term = sub(scale(n2, d1), scale(n1, d2));
        let origin = scale(cross(term, dir), 1.0 / denom);
        Self::new(origin, dir)
    }

    /// Compute the line passing through `point` along the normal of `plane`.
    /// Example: `WorkAxisLine::normal_to_plane_through_point(SketchPlane::xy(), [1., 2., 3.])?`.
    pub fn normal_to_plane_through_point(
        plane: SketchPlane,
        point: [f64; 3],
    ) -> Result<Self, WorkAxisError> {
        require_axis_origin(point)?;
        Self::new(point, plane.normal())
    }

    /// Compute the line passing through `point` parallel to `axis`, rejecting points on `axis`.
    /// Example: `WorkAxisLine::parallel_to_line_through_point(z_axis, [1., 0., 0.])?`.
    pub fn parallel_to_line_through_point(
        axis: WorkAxisLine,
        point: [f64; 3],
    ) -> Result<Self, WorkAxisError> {
        require_axis_origin(point)?;
        let offset = sub(point, axis.origin());
        let perp = cross(offset, axis.direction());
        let distance = dot(perp, perp).sqrt();
        if !distance.is_finite() || distance <= POINT_ON_AXIS_EPSILON {
            return Err(WorkAxisError::Origin(point));
        }
        Self::new(point, axis.direction())
    }
}

use crate::vec3::dot;

use crate::vec3::cross;

use crate::vec3::sub;

use crate::vec3::scale;

#[cfg(test)]
#[path = "constructors_tests.rs"]
mod tests;
