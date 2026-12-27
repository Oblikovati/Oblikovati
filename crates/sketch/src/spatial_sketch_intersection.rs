// SPDX-License-Identifier: GPL-2.0-only
//! 3D Sketch Intersection Curve geometry, planar face-plane intersection math, and validation.
use std::collections::BTreeSet;

use super::{SpatialSketch, SpatialSketchPoint};
use crate::sketch::SketchEntityId;

fn is_false(value: &bool) -> bool {
    !*value
}

/// A 3D intersection curve between two points in the same spatial sketch. It is straight when two
/// planes make it; a curved surface gives it the points of `path`.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchIntersectionCurve {
    pub id: SketchEntityId,
    pub endpoints: [SketchEntityId; 2],
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub path: Vec<[f64; 3]>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub construction: bool,
}

impl SpatialSketchIntersectionCurve {
    /// Validate nonzero identity and distinct existing endpoints in the same sketch.
    pub fn validate(&self, points: &BTreeSet<SketchEntityId>) -> Result<(), String> {
        let id = self.id;
        if id.0 == 0 {
            return Err(format!(
                "spatial intersection curve {id:?}: expected a nonzero identity"
            ));
        }
        let [start, end] = self.endpoints;
        if start == end {
            return Err(format!(
                "spatial intersection curve {id:?}: endpoints must be distinct"
            ));
        }
        if !points.contains(&start) || !points.contains(&end) {
            return Err(format!(
                "spatial intersection curve {id:?}: endpoints must exist in the same sketch"
            ));
        }
        self.validate_path()
    }

    fn validate_path(&self) -> Result<(), String> {
        if self.path.len() == 1 || !self.path.iter().flatten().all(|c| c.is_finite()) {
            return Err(format!(
                "spatial intersection curve {:?} path of {} points: expected no points, or two or more finite points",
                self.id,
                self.path.len()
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
    let (Some(fn_unit), Some(pn_unit)) = (normalize3(face_normal), normalize3(plane_normal)) else {
        return Vec::new();
    };
    let Some(dir) = normalize3(cross3(fn_unit, pn_unit)) else {
        return Vec::new();
    };
    let mut hits: Vec<_> = face_boundary_segments
        .iter()
        .filter_map(|&seg| boundary_plane_hit(seg, plane_origin, pn_unit, face_origin, dir))
        .collect();
    hits.sort_by(|a, b| a.0.total_cmp(&b.0));
    pair_unique_hits(hits)
}

fn boundary_plane_hit(
    [a, b]: [[f64; 3]; 2],
    plane_origin: [f64; 3],
    pn_unit: [f64; 3],
    face_origin: [f64; 3],
    dir: [f64; 3],
) -> Option<(f64, [f64; 3])> {
    let tol = crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
    let da = dot3(sub3(a, plane_origin), pn_unit);
    let db = dot3(sub3(b, plane_origin), pn_unit);
    let same_side =
        (da.abs() <= tol && db.abs() <= tol) || (da > tol && db > tol) || (da < -tol && db < -tol);
    let denom = da - db;
    if same_side || denom.abs() <= crate::tolerances::PARAMETRIC_TOL {
        return None;
    }
    let pt = crate::vec3::lerp(a, b, (da / denom).clamp(0.0, 1.0));
    Some((dot3(sub3(pt, face_origin), dir), pt))
}

fn pair_unique_hits(hits: Vec<(f64, [f64; 3])>) -> Vec<[[f64; 3]; 2]> {
    let mut unique: Vec<[f64; 3]> = Vec::new();
    for (_, pt) in hits {
        if unique.last().is_none_or(|&prev| distance3(prev, pt) > 1e-4) {
            unique.push(pt);
        }
    }
    unique
        .as_chunks::<2>()
        .0
        .iter()
        .copied()
        .filter(|&[a, b]| distance3(a, b) > 1e-4)
        .collect()
}

impl SpatialSketch {
    /// Return all 3D intersection curves stored in this sketch.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.intersection_curves(); }
    /// ```
    pub fn intersection_curves(&self) -> &[SpatialSketchIntersectionCurve] {
        &self.extended.intersection_curves
    }

    /// The points through which an intersection curve goes; `None` when an end point is missing.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) {
    ///     let _ = s.intersection_curves().iter().map(|curve| s.intersection_path(curve));
    /// }
    /// ```
    pub fn intersection_path(
        &self,
        curve: &SpatialSketchIntersectionCurve,
    ) -> Option<Vec<[f64; 3]>> {
        if !curve.path.is_empty() {
            return Some(curve.path.clone());
        }
        let [start, end] = curve.endpoints;
        Some(vec![self.point(start)?.position, self.point(end)?.position])
    }

    /// Replace points and intersection curves while preserving all other sketch geometry.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: oblikovati_sketch::Sketch3D) { let _ = s.with_points_and_intersection_curves(vec![], vec![]); }
    /// ```
    pub fn with_points_and_intersection_curves(
        mut self,
        points: Vec<SpatialSketchPoint>,
        intersection_curves: Vec<SpatialSketchIntersectionCurve>,
    ) -> Result<Self, String> {
        self.points = points;
        self.extended.intersection_curves = intersection_curves;
        self.rebuild_validated()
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
        self.extended.intersection_curves = intersection_curves;
        Ok(())
    }
}

use crate::vec3::sub as sub3;

use crate::vec3::dot as dot3;

use crate::vec3::cross as cross3;

fn normalize3(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = dot3(v, v).sqrt();
    if len <= crate::tolerances::DIRECTION_TOL {
        return None;
    }
    Some([v[0] / len, v[1] / len, v[2] / len])
}

fn distance3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = sub3(a, b);
    dot3(d, d).sqrt()
}

#[cfg(test)]
#[path = "spatial_sketch_intersection_tests.rs"]
mod tests;
