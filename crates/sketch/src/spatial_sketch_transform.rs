// SPDX-License-Identifier: GPL-2.0-only
//! 3D spatial sketch transform frames, point transforms, and entity placement operations.
use super::SpatialSketch;
use crate::sketch::SketchEntityId;
use std::collections::BTreeSet;

const AXIS_LEN_EPS: f64 = 1e-12;

/// Local right-handed triad frame used by 3D Sketch `3D Transform`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpatialTransformFrame {
    pub origin: [f64; 3],
    pub axes: [[f64; 3]; 3],
}

impl Default for SpatialTransformFrame {
    fn default() -> Self {
        Self::world([0.0, 0.0, 0.0])
    }
}

impl SpatialTransformFrame {
    /// World-aligned triad centered at `origin`.
    pub const fn world(origin: [f64; 3]) -> Self {
        Self {
            origin,
            axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        }
    }

    /// Build a right-handed orthonormal triad whose primary X axis aligns with `direction`.
    pub fn oriented_to_axis(origin: [f64; 3], direction: [f64; 3]) -> Option<Self> {
        let x = normalize3(direction)?;
        let ref_vec = if x[2].abs() < 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let y = normalize3(cross3(ref_vec, x))?;
        let z = normalize3(cross3(x, y))?;
        Some(Self {
            origin,
            axes: [x, y, z],
        })
    }
}

/// Rigid translation and rotation expressed in a `SpatialTransformFrame`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpatialTransformSpec {
    pub frame: SpatialTransformFrame,
    pub translation_local: [f64; 3],
    pub rotation_deg_local: [f64; 3],
}

/// Transform a 3D point by local-frame rotations (X, Y, Z in degrees) and local translation.
pub fn transform_point_3d(point: [f64; 3], spec: &SpatialTransformSpec) -> [f64; 3] {
    let origin = spec.frame.origin;
    let mut rel = crate::vec3::sub(point, origin);
    for (axis_idx, &deg) in spec.rotation_deg_local.iter().enumerate() {
        if deg.abs() > crate::tolerances::PARAMETRIC_TOL {
            rel = rotate_around_unit_axis(rel, spec.frame.axes[axis_idx], deg.to_radians());
        }
    }
    crate::vec3::add(crate::vec3::add(origin, rel), local_translation_delta(spec))
}

fn local_translation_delta(spec: &SpatialTransformSpec) -> [f64; 3] {
    let [tx, ty, tz] = spec.translation_local;
    let [ax, ay, az] = spec.frame.axes;
    [
        ax[0] * tx + ay[0] * ty + az[0] * tz,
        ax[1] * tx + ay[1] * ty + az[1] * tz,
        ax[2] * tx + ay[2] * ty + az[2] * tz,
    ]
}

impl SpatialSketch {
    /// Apply a 3D transform to the unique defining points of `line_ids` and `point_ids`.
    pub fn transform_entities(
        &self,
        line_ids: &[SketchEntityId],
        point_ids: &[SketchEntityId],
        spec: &SpatialTransformSpec,
    ) -> Result<Self, String> {
        let targets = self.collect_transform_points(line_ids, point_ids);
        if targets.is_empty() {
            return Ok(self.clone());
        }
        let mut updated = self.clone();
        for pt in &mut updated.points {
            if targets.contains(&pt.id) {
                pt.position = Self::checked_transform_point(pt.position, spec)?;
            }
        }
        Ok(updated)
    }

    fn checked_transform_point(
        pos: [f64; 3],
        spec: &SpatialTransformSpec,
    ) -> Result<[f64; 3], String> {
        let next = transform_point_3d(pos, spec);
        if !next.iter().all(|c| c.is_finite()) {
            return Err("3D Transform produced non-finite coordinates".to_owned());
        }
        Ok(next)
    }

    fn collect_transform_points(
        &self,
        line_ids: &[SketchEntityId],
        point_ids: &[SketchEntityId],
    ) -> BTreeSet<SketchEntityId> {
        let mut targets: BTreeSet<_> = point_ids
            .iter()
            .copied()
            .filter(|&p| self.point(p).is_some())
            .collect();
        for line in line_ids.iter().filter_map(|&lid| self.line(lid)) {
            targets.extend(line.endpoints);
        }
        targets
    }
}

fn normalize3(v: [f64; 3]) -> Option<[f64; 3]> {
    let len_sq = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    if !len_sq.is_finite() || len_sq <= AXIS_LEN_EPS {
        return None;
    }
    let inv = 1.0 / len_sq.sqrt();
    Some([v[0] * inv, v[1] * inv, v[2] * inv])
}

use crate::vec3::cross as cross3;

use crate::vec3::dot as dot3;

fn rotate_around_unit_axis(v: [f64; 3], k: [f64; 3], rad: f64) -> [f64; 3] {
    let (s, c) = rad.sin_cos();
    let kv = cross3(k, v);
    let kd = dot3(k, v);
    [
        v[0] * c + kv[0] * s + k[0] * kd * (1.0 - c),
        v[1] * c + kv[1] * s + k[1] * kd * (1.0 - c),
        v[2] * c + kv[2] * s + k[2] * kd * (1.0 - c),
    ]
}

#[cfg(test)]
#[path = "spatial_sketch_transform_tests.rs"]
mod tests;
