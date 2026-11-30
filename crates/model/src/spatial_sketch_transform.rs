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
    let mut rel = [
        point[0] - origin[0],
        point[1] - origin[1],
        point[2] - origin[2],
    ];
    for (axis_idx, &deg) in spec.rotation_deg_local.iter().enumerate() {
        if deg.abs() > 1e-12 {
            rel = rotate_around_unit_axis(rel, spec.frame.axes[axis_idx], deg.to_radians());
        }
    }
    let tx = spec.translation_local[0];
    let ty = spec.translation_local[1];
    let tz = spec.translation_local[2];
    let [ax, ay, az] = spec.frame.axes;
    let delta = [
        ax[0] * tx + ay[0] * ty + az[0] * tz,
        ax[1] * tx + ay[1] * ty + az[1] * tz,
        ax[2] * tx + ay[2] * ty + az[2] * tz,
    ];
    [
        origin[0] + rel[0] + delta[0],
        origin[1] + rel[1] + delta[1],
        origin[2] + rel[2] + delta[2],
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
        let mut target_points = BTreeSet::new();
        for &pid in point_ids {
            if self.point(pid).is_some() {
                target_points.insert(pid);
            }
        }
        for &lid in line_ids {
            if let Some(line) = self.line(lid) {
                target_points.insert(line.endpoints[0]);
                target_points.insert(line.endpoints[1]);
            }
        }
        if target_points.is_empty() {
            return Ok(self.clone());
        }
        let mut updated = self.clone();
        for pt in &mut updated.points {
            if target_points.contains(&pt.id) {
                let next = transform_point_3d(pt.position, spec);
                if !next.iter().all(|c| c.is_finite()) {
                    return Err("3D Transform produced non-finite coordinates".to_owned());
                }
                pt.position = next;
            }
        }
        Ok(updated)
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

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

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
mod tests {
    use super::*;
    use crate::{
        document_sketch::DocumentSketchId,
        spatial_sketch::{SpatialSketchLine, SpatialSketchPoint},
    };

    #[test]
    fn oriented_frame_to_world_y_is_orthonormal_and_distinct_from_world() {
        let frame = SpatialTransformFrame::oriented_to_axis([1.0, 2.0, 3.0], [0.0, 1.0, 0.0])
            .expect("valid Y axis");
        assert_eq!(frame.origin, [1.0, 2.0, 3.0]);
        assert!((frame.axes[0][1] - 1.0).abs() < 1e-9);
        assert!(dot3(frame.axes[0], frame.axes[1]).abs() < 1e-9);
        assert!(dot3(frame.axes[1], frame.axes[2]).abs() < 1e-9);
        assert!(dot3(frame.axes[0], frame.axes[2]).abs() < 1e-9);
        assert_ne!(
            frame.axes,
            SpatialTransformFrame::world([1.0, 2.0, 3.0]).axes
        );
    }

    #[test]
    fn transform_entities_translates_and_rotates_selected_line_only() {
        let p1 = SketchEntityId(1);
        let p2 = SketchEntityId(2);
        let p3 = SketchEntityId(3);
        let l1 = SketchEntityId(10);
        let sketch = SpatialSketch::with_all_geometry(
            DocumentSketchId(1),
            Some("3D Sketch1".into()),
            vec![
                SpatialSketchPoint {
                    id: p1,
                    position: [-2.0, 0.0, 0.0],
                },
                SpatialSketchPoint {
                    id: p2,
                    position: [0.0, 0.0, 0.0],
                },
                SpatialSketchPoint {
                    id: p3,
                    position: [2.0, 0.0, 1.0],
                },
            ],
            vec![SpatialSketchLine {
                id: l1,
                endpoints: [p1, p2],
                construction: false,
            }],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            true,
        )
        .expect("valid spatial sketch");

        let spec = SpatialTransformSpec {
            frame: SpatialTransformFrame::world([0.0, 0.0, 0.0]),
            translation_local: [1.0, 2.0, 0.0],
            rotation_deg_local: [0.0, 90.0, 0.0],
        };
        let moved = sketch
            .transform_entities(&[l1], &[], &spec)
            .expect("transform succeeds");
        let m1 = moved.point(p1).expect("p1").position;
        let m2 = moved.point(p2).expect("p2").position;
        let m3 = moved.point(p3).expect("p3").position;
        assert!((m1[0] - 1.0).abs() < 1e-9);
        assert!((m1[1] - 2.0).abs() < 1e-9);
        assert!((m1[2] - 2.0).abs() < 1e-9);
        assert!((m2[0] - 1.0).abs() < 1e-9);
        assert!((m2[1] - 2.0).abs() < 1e-9);
        assert!(m2[2].abs() < 1e-9);
        assert_eq!(m3, [2.0, 0.0, 1.0]);
    }
}
