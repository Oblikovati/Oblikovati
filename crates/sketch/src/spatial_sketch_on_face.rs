// SPDX-License-Identifier: GPL-2.0-only
//! 3D spatial sketch On Face point constraint tying a sketch point to a model face.
use std::collections::BTreeSet;

use super::{SpatialSketch, SpatialSketchPoint};
use crate::sketch::SketchEntityId;

fn is_false(value: &bool) -> bool {
    !*value
}

/// A 3D On Face relation constraining a spatial sketch point to lie on a solid model face.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchOnFaceConstraint {
    pub id: SketchEntityId,
    pub point: SketchEntityId,
    pub face_index: usize,
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
}

/// Project a 3D point orthogonally onto the plane defined by `plane_origin` and `plane_normal`.
/// Example: `project_point_onto_plane([-1.0, -1.25, 3.0], [0.0, 0.0, 2.0], [0.0, 0.0, 1.0])?`.
pub fn project_point_onto_plane(
    point: [f64; 3],
    plane_origin: [f64; 3],
    plane_normal: [f64; 3],
) -> Result<[f64; 3], String> {
    if ![point, plane_origin, plane_normal]
        .iter()
        .flatten()
        .all(|v| v.is_finite())
    {
        return Err("3D on-face: non-finite point or plane coordinates".into());
    }
    let len = crate::vec3::norm(plane_normal);
    if !len.is_finite() || len < crate::tolerances::DIRECTION_TOL {
        return Err("3D on-face: target plane has degenerate normal".into());
    }
    let n = crate::vec3::scale(plane_normal, 1.0 / len);
    let signed_dist = crate::vec3::dot(crate::vec3::sub(point, plane_origin), n);
    Ok(crate::vec3::sub(point, crate::vec3::scale(n, signed_dist)))
}

impl SpatialSketch {
    /// Return all 3D On Face constraints in this sketch.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.on_face_constraints(); }
    /// ```
    pub fn on_face_constraints(&self) -> &[SpatialSketchOnFaceConstraint] {
        &self.extended.on_face_constraints
    }

    /// Replace On Face constraints while preserving all other sketch geometry.
    pub fn with_on_face_constraints(
        mut self,
        on_face_constraints: Vec<SpatialSketchOnFaceConstraint>,
    ) -> Result<Self, String> {
        self.set_validated_on_face_constraints(on_face_constraints)?;
        Ok(self)
    }

    /// Replace points and On Face constraints while preserving all other sketch geometry.
    pub fn with_points_and_on_face_constraints(
        mut self,
        points: Vec<SpatialSketchPoint>,
        on_face_constraints: Vec<SpatialSketchOnFaceConstraint>,
    ) -> Result<Self, String> {
        self.points = points;
        self.rebuild_core_validated()?
            .with_on_face_constraints(on_face_constraints)
    }

    pub(super) fn set_validated_on_face_constraints(
        &mut self,
        on_face_constraints: Vec<SpatialSketchOnFaceConstraint>,
    ) -> Result<(), String> {
        let point_ids: BTreeSet<_> = self.points.iter().map(|p| p.id).collect();
        let mut ids = BTreeSet::new();
        for c in &on_face_constraints {
            validate_on_face_constraint(c, &point_ids, &mut ids)?;
        }
        self.extended.on_face_constraints = on_face_constraints;
        Ok(())
    }
}

fn validate_on_face_constraint(
    c: &SpatialSketchOnFaceConstraint,
    point_ids: &BTreeSet<SketchEntityId>,
    ids: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    if c.id.0 == 0 || !ids.insert(c.id) {
        return Err(format!(
            "spatial on-face constraint {:?}: expected a unique nonzero identity",
            c.id
        ));
    }
    if !point_ids.contains(&c.point) {
        return Err(format!(
            "spatial on-face constraint {:?} point {:?}: expected a point in the same sketch",
            c.id, c.point
        ));
    }
    Ok(())
}

#[cfg(test)]
#[path = "spatial_sketch_on_face_tests.rs"]
mod tests;
