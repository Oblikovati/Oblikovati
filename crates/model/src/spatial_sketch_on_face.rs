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
    if !point.iter().all(|v| v.is_finite())
        || !plane_origin.iter().all(|v| v.is_finite())
        || !plane_normal.iter().all(|v| v.is_finite())
    {
        return Err("3D on-face: non-finite point or plane coordinates".into());
    }
    let norm = (plane_normal[0] * plane_normal[0]
        + plane_normal[1] * plane_normal[1]
        + plane_normal[2] * plane_normal[2])
        .sqrt();
    if !norm.is_finite() || norm < 1e-9 {
        return Err("3D on-face: target plane has degenerate normal".into());
    }
    let n = [
        plane_normal[0] / norm,
        plane_normal[1] / norm,
        plane_normal[2] / norm,
    ];
    let diff = [
        point[0] - plane_origin[0],
        point[1] - plane_origin[1],
        point[2] - plane_origin[2],
    ];
    let signed_dist = diff[0] * n[0] + diff[1] * n[1] + diff[2] * n[2];
    Ok([
        point[0] - signed_dist * n[0],
        point[1] - signed_dist * n[1],
        point[2] - signed_dist * n[2],
    ])
}

impl SpatialSketch {
    /// Return all 3D On Face constraints in this sketch.
    pub fn on_face_constraints(&self) -> &[SpatialSketchOnFaceConstraint] {
        &self.on_face_constraints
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
        self,
        points: Vec<SpatialSketchPoint>,
        on_face_constraints: Vec<SpatialSketchOnFaceConstraint>,
    ) -> Result<Self, String> {
        Self::build_validated(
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
        )?
        .with_on_face_constraints(on_face_constraints)
    }

    pub(super) fn set_validated_on_face_constraints(
        &mut self,
        on_face_constraints: Vec<SpatialSketchOnFaceConstraint>,
    ) -> Result<(), String> {
        let point_ids: BTreeSet<SketchEntityId> = self.points.iter().map(|p| p.id).collect();
        let mut ids: BTreeSet<SketchEntityId> = BTreeSet::new();
        for c in &on_face_constraints {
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
        }
        self.on_face_constraints = on_face_constraints;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document_sketch::DocumentSketchId;
    use crate::spatial_sketch::SpatialSketchLine;

    #[test]
    fn projects_endpoint_orthogonally_onto_top_face_plane() {
        let projected =
            project_point_onto_plane([-1.0, -1.25, 3.0], [0.0, 0.0, 2.0], [0.0, 0.0, 1.0])
                .expect("projection should succeed");
        assert!((projected[0] - (-1.0)).abs() < 1e-9);
        assert!((projected[1] - (-1.25)).abs() < 1e-9);
        assert!((projected[2] - 2.0).abs() < 1e-9);
    }

    #[test]
    fn updates_points_and_persists_on_face_constraint() {
        let sketch = SpatialSketch::new(
            DocumentSketchId(1),
            Some("3D Sketch1".into()),
            vec![
                SpatialSketchPoint {
                    id: SketchEntityId(1),
                    position: [-2.0, -1.25, 3.0],
                },
                SpatialSketchPoint {
                    id: SketchEntityId(2),
                    position: [-1.0, -1.25, 3.0],
                },
            ],
            vec![SpatialSketchLine {
                id: SketchEntityId(3),
                endpoints: [SketchEntityId(1), SketchEntityId(2)],
                construction: false,
            }],
        )
        .expect("valid sketch");
        let mut points = sketch.points().to_vec();
        points[1].position =
            project_point_onto_plane(points[1].position, [0.0, 0.0, 2.0], [0.0, 0.0, 1.0])
                .expect("projected");
        let updated = sketch
            .with_points_and_on_face_constraints(
                points,
                vec![SpatialSketchOnFaceConstraint {
                    id: SketchEntityId(4),
                    point: SketchEntityId(2),
                    face_index: 5,
                    hidden: false,
                }],
            )
            .expect("updated sketch");
        assert_eq!(updated.on_face_constraints().len(), 1);
        assert!((updated.point(SketchEntityId(2)).expect("pt").position[2] - 2.0).abs() < 1e-9);
    }
}
