// SPDX-License-Identifier: GPL-2.0-only
//! 3D Sketch Intersection Curve geometry, planar face-plane intersection math, and validation.
use std::collections::BTreeSet;

use super::{SpatialSketch, SpatialSketchPoint};
use crate::sketch::SketchEntityId;

fn is_false(value: &bool) -> bool {
    !*value
}

/// A straight 3D intersection curve segment referencing two points in the same spatial sketch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchIntersectionCurve {
    pub id: SketchEntityId,
    pub endpoints: [SketchEntityId; 2],
    #[serde(default, skip_serializing_if = "is_false")]
    pub construction: bool,
}

impl SpatialSketchIntersectionCurve {
    /// Validate nonzero identity and distinct existing endpoints in the same sketch.
    pub fn validate(&self, points: &BTreeSet<SketchEntityId>) -> Result<(), String> {
        if self.id.0 == 0 {
            return Err(format!(
                "spatial intersection curve {:?}: expected a nonzero identity",
                self.id
            ));
        }
        let [start, end] = self.endpoints;
        if start == end {
            return Err(format!(
                "spatial intersection curve {:?}: endpoints must be distinct",
                self.id
            ));
        }
        if !points.contains(&start) || !points.contains(&end) {
            return Err(format!(
                "spatial intersection curve {:?}: endpoints must exist in the same sketch",
                self.id
            ));
        }
        Ok(())
    }
}

/// Compute straight intersection segments between a bounded planar face and a cutting plane.
///
/// Returns an empty vector when the face and cutting plane are parallel, coplanar, or do not
/// cross the face interior.
pub fn intersect_planar_face_with_plane(
    face_origin: [f64; 3],
    face_normal: [f64; 3],
    face_boundary_segments: &[[[f64; 3]; 2]],
    plane_origin: [f64; 3],
    plane_normal: [f64; 3],
) -> Vec<[[f64; 3]; 2]> {
    let Some(fn_unit) = normalize3(face_normal) else {
        return Vec::new();
    };
    let Some(pn_unit) = normalize3(plane_normal) else {
        return Vec::new();
    };
    let Some(dir) = normalize3(cross3(fn_unit, pn_unit)) else {
        return Vec::new();
    };
    let plane_tol = 1e-6;
    let mut hits: Vec<(f64, [f64; 3])> = Vec::new();
    for &[a, b] in face_boundary_segments {
        let da = dot3(sub3(a, plane_origin), pn_unit);
        let db = dot3(sub3(b, plane_origin), pn_unit);
        if da.abs() <= plane_tol && db.abs() <= plane_tol {
            continue;
        }
        if (da > plane_tol && db > plane_tol) || (da < -plane_tol && db < -plane_tol) {
            continue;
        }
        let denom = da - db;
        if denom.abs() <= 1e-12 {
            continue;
        }
        let t = (da / denom).clamp(0.0, 1.0);
        let point = [
            a[0] + t * (b[0] - a[0]),
            a[1] + t * (b[1] - a[1]),
            a[2] + t * (b[2] - a[2]),
        ];
        let s = dot3(sub3(point, face_origin), dir);
        hits.push((s, point));
    }
    hits.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut unique: Vec<[f64; 3]> = Vec::new();
    for (_, pt) in hits {
        if unique.last().is_none_or(|&prev| distance3(prev, pt) > 1e-4) {
            unique.push(pt);
        }
    }
    let mut segments = Vec::new();
    for &[a, b] in unique.as_chunks::<2>().0 {
        if distance3(a, b) > 1e-4 {
            segments.push([a, b]);
        }
    }
    segments
}

impl SpatialSketch {
    /// Return all 3D intersection curves stored in this sketch.
    pub fn intersection_curves(&self) -> &[SpatialSketchIntersectionCurve] {
        &self.intersection_curves
    }

    /// Resolve the two 3D endpoint coordinates of an intersection curve.
    pub fn intersection_curve_endpoints(
        &self,
        curve: &SpatialSketchIntersectionCurve,
    ) -> Option<([f64; 3], [f64; 3])> {
        let a = self.point(curve.endpoints[0])?.position;
        let b = self.point(curve.endpoints[1])?.position;
        Some((a, b))
    }

    /// Replace points and intersection curves while preserving all other sketch geometry.
    pub fn with_points_and_intersection_curves(
        self,
        points: Vec<SpatialSketchPoint>,
        intersection_curves: Vec<SpatialSketchIntersectionCurve>,
    ) -> Result<Self, String> {
        let curves_on_face = self.curves_on_face;
        let on_face = self.on_face_constraints;
        let smooth = self.smooth_constraints;
        let dimensions = self.dimensions;
        let mut built = Self::build_validated(
            self.id,
            self.name,
            points,
            self.lines,
            self.arcs,
            self.splines,
            self.center_points,
            self.helices,
            self.constraints,
            self.axis_constraints,
            self.fix_constraints,
            self.colinear_constraints,
            self.equal_constraints,
            self.parallel_constraints,
            self.perpendicular_constraints,
            self.tangent_constraints,
            self.length_annotations,
            self.radius_annotations,
            self.visible,
        )?;
        built.set_validated_curves_on_face(curves_on_face)?;
        built.set_validated_intersection_curves(intersection_curves)?;
        built.set_validated_on_face_constraints(on_face)?;
        built.set_validated_smooth_constraints(smooth)?;
        built.set_validated_dimensions(dimensions)?;
        Ok(built)
    }

    pub(super) fn set_validated_intersection_curves(
        &mut self,
        intersection_curves: Vec<SpatialSketchIntersectionCurve>,
    ) -> Result<(), String> {
        let point_ids: BTreeSet<SketchEntityId> = self.points.iter().map(|p| p.id).collect();
        let mut seen = BTreeSet::new();
        for curve in &intersection_curves {
            if !seen.insert(curve.id) {
                return Err(format!(
                    "spatial intersection curve {:?}: duplicate identity",
                    curve.id
                ));
            }
            curve.validate(&point_ids)?;
        }
        self.intersection_curves = intersection_curves;
        Ok(())
    }
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize3(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = dot3(v, v).sqrt();
    if len <= 1e-9 {
        return None;
    }
    Some([v[0] / len, v[1] / len, v[2] / len])
}

fn distance3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = sub3(a, b);
    dot3(d, d).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document_sketch::DocumentSketchId;

    fn front_face_boundary() -> Vec<[[f64; 3]; 2]> {
        let c0 = [-2.0, -1.25, 2.0];
        let c1 = [2.0, -1.25, 2.0];
        let c2 = [2.0, 1.25, 2.0];
        let c3 = [-2.0, 1.25, 2.0];
        vec![[c0, c1], [c1, c2], [c2, c3], [c3, c0]]
    }

    #[test]
    fn parallel_separated_face_and_xy_plane_produce_no_intersection() {
        let segs = intersect_planar_face_with_plane(
            [0.0, 0.0, 2.0],
            [0.0, 0.0, 1.0],
            &front_face_boundary(),
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
        );
        assert!(segs.is_empty());
    }

    #[test]
    fn centered_front_face_and_yz_plane_produce_vertical_segment() {
        let segs = intersect_planar_face_with_plane(
            [0.0, 0.0, 2.0],
            [0.0, 0.0, 1.0],
            &front_face_boundary(),
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
        );
        assert_eq!(segs.len(), 1);
        let [a, b] = segs[0];
        assert!(a[0].abs() < 1e-6 && b[0].abs() < 1e-6);
        assert!((a[2] - 2.0).abs() < 1e-6 && (b[2] - 2.0).abs() < 1e-6);
        assert!((a[1] - (-1.25)).abs() < 1e-6);
        assert!((b[1] - 1.25).abs() < 1e-6);
    }

    #[test]
    fn plane_outside_face_bounds_produces_no_intersection() {
        let segs = intersect_planar_face_with_plane(
            [0.0, 0.0, 2.0],
            [0.0, 0.0, 1.0],
            &front_face_boundary(),
            [5.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
        );
        assert!(segs.is_empty());
    }

    #[test]
    fn persists_intersection_curve_in_recipe_round_trip() {
        let sketch = SpatialSketch::new(
            DocumentSketchId(1),
            Some("3D Sketch3".into()),
            vec![
                SpatialSketchPoint {
                    id: SketchEntityId(1),
                    position: [0.0, -1.25, 2.0],
                },
                SpatialSketchPoint {
                    id: SketchEntityId(2),
                    position: [0.0, 1.25, 2.0],
                },
            ],
            Vec::new(),
        )
        .expect("valid sketch");
        let curve = SpatialSketchIntersectionCurve {
            id: SketchEntityId(3),
            endpoints: [SketchEntityId(1), SketchEntityId(2)],
            construction: false,
        };
        let pts = sketch.points().to_vec();
        let updated = sketch
            .with_points_and_intersection_curves(pts, vec![curve])
            .expect("updated");
        assert_eq!(updated.intersection_curves(), &[curve]);
        let restored = SpatialSketch::from_recipe(&updated.recipe()).expect("restored");
        assert_eq!(restored.intersection_curves(), &[curve]);
    }
}
