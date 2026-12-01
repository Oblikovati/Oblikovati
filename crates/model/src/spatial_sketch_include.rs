// SPDX-License-Identifier: GPL-2.0-only
//! Associative 3D Sketch Include Geometry curves, validation, and recipe preservation.
use std::collections::BTreeSet;

use super::{SpatialSketch, SpatialSketchPoint};
use crate::sketch::SketchEntityId;

fn is_false(value: &bool) -> bool {
    !*value
}

/// An associative 3D curve copied into a 3D sketch from existing model edges, 2D sketch geometry,
/// or imported wireframe data.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchIncludedCurve {
    pub id: SketchEntityId,
    pub endpoints: [SketchEntityId; 2],
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub samples: Vec<[f64; 3]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub source_edge_key: Vec<u8>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub link_broken: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub construction: bool,
}

impl SpatialSketchIncludedCurve {
    /// Validate identity, distinct endpoints in the sketch, and finite sample points.
    pub fn validate(&self, points: &BTreeSet<SketchEntityId>) -> Result<(), String> {
        if self.id.0 == 0 {
            return Err(format!(
                "spatial included curve {:?}: expected a nonzero identity",
                self.id
            ));
        }
        if self.endpoints[0] == self.endpoints[1] {
            return Err(format!(
                "spatial included curve {:?}: expected distinct endpoint identities",
                self.id
            ));
        }
        for endpoint in self.endpoints {
            if !points.contains(&endpoint) {
                return Err(format!(
                    "spatial included curve {:?} endpoint {endpoint:?}: expected a point in the same sketch",
                    self.id
                ));
            }
        }
        for sample in &self.samples {
            if !sample.iter().all(|v| v.is_finite()) {
                return Err(format!(
                    "spatial included curve {:?}: expected finite sample coordinates",
                    self.id
                ));
            }
        }
        Ok(())
    }

    /// Exact structural comparison for persistence and round-trip tests.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.id == other.id
            && self.endpoints == other.endpoints
            && self.source_edge_key == other.source_edge_key
            && self.link_broken == other.link_broken
            && self.construction == other.construction
            && self.samples.len() == other.samples.len()
            && self
                .samples
                .iter()
                .zip(&other.samples)
                .all(|(a, b)| (0..3).all(|i| a[i].to_bits() == b[i].to_bits()))
    }
}

impl SpatialSketch {
    /// Return all included associative curves in this 3D sketch.
    pub fn included_curves(&self) -> &[SpatialSketchIncludedCurve] {
        &self.included_curves
    }

    /// Look up an included curve by entity identity.
    pub fn included_curve(&self, id: SketchEntityId) -> Option<&SpatialSketchIncludedCurve> {
        self.included_curves.iter().find(|curve| curve.id == id)
    }

    /// Return ordered 3D polyline points for rendering and hit-testing an included curve.
    pub fn included_curve_samples(
        &self,
        curve: &SpatialSketchIncludedCurve,
    ) -> Option<Vec<[f64; 3]>> {
        if curve.samples.len() >= 2 {
            return Some(curve.samples.clone());
        }
        let a = self.point(curve.endpoints[0])?.position;
        let b = self.point(curve.endpoints[1])?.position;
        Some(vec![a, b])
    }

    /// Replace included curves while preserving all other sketch geometry.
    pub fn with_included_curves(
        mut self,
        included_curves: Vec<SpatialSketchIncludedCurve>,
    ) -> Result<Self, String> {
        self.set_validated_included_curves(included_curves)?;
        Ok(self)
    }

    /// Replace points and included curves while preserving all other sketch geometry.
    pub fn with_points_and_included_curves(
        self,
        points: Vec<SpatialSketchPoint>,
        included_curves: Vec<SpatialSketchIncludedCurve>,
    ) -> Result<Self, String> {
        let on_face = self.on_face_constraints;
        let smooth = self.smooth_constraints;
        let dimensions = self.dimensions;
        let curves_on_face = self.curves_on_face;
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
        built.set_validated_on_face_constraints(on_face)?;
        built.set_validated_smooth_constraints(smooth)?;
        built.set_validated_dimensions(dimensions)?;
        built.set_validated_curves_on_face(curves_on_face)?;
        built.set_validated_included_curves(included_curves)?;
        Ok(built)
    }

    pub(super) fn set_validated_included_curves(
        &mut self,
        included_curves: Vec<SpatialSketchIncludedCurve>,
    ) -> Result<(), String> {
        let point_ids: BTreeSet<SketchEntityId> = self.points.iter().map(|p| p.id).collect();
        let mut ids: BTreeSet<SketchEntityId> = BTreeSet::new();
        for curve in &included_curves {
            if !ids.insert(curve.id) {
                return Err(format!(
                    "spatial included curve {:?}: expected a unique identity",
                    curve.id
                ));
            }
            curve.validate(&point_ids)?;
        }
        self.included_curves = included_curves;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document_sketch::DocumentSketchId;

    #[test]
    fn validates_and_round_trips_included_curve_recipe() {
        let p1 = SpatialSketchPoint {
            id: SketchEntityId(1),
            position: [0.0, 0.0, 2.0],
        };
        let p2 = SpatialSketchPoint {
            id: SketchEntityId(2),
            position: [-4.0, 0.0, 2.0],
        };
        let curve = SpatialSketchIncludedCurve {
            id: SketchEntityId(3),
            endpoints: [p1.id, p2.id],
            samples: vec![p1.position, p2.position],
            source_edge_key: vec![1, 2, 3],
            link_broken: false,
            construction: false,
        };
        let sketch = SpatialSketch::new(
            DocumentSketchId(1),
            Some("3D Sketch3".into()),
            vec![p1, p2],
            Vec::new(),
        )
        .expect("create spatial sketch")
        .with_included_curves(vec![curve.clone()])
        .expect("attach included curve");
        assert_eq!(sketch.included_curves(), std::slice::from_ref(&curve));
        let recipe = sketch.recipe();
        let restored = SpatialSketch::from_recipe(&recipe).expect("restore recipe");
        assert!(sketch.same_recipe(&restored));
        assert_eq!(restored.included_curves(), &[curve]);
    }

    #[test]
    fn rejects_included_curve_with_identical_endpoints() {
        let p1 = SpatialSketchPoint {
            id: SketchEntityId(1),
            position: [0.0, 0.0, 2.0],
        };
        let bad = SpatialSketchIncludedCurve {
            id: SketchEntityId(2),
            endpoints: [p1.id, p1.id],
            samples: Vec::new(),
            source_edge_key: Vec::new(),
            link_broken: false,
            construction: false,
        };
        let err = SpatialSketch::new(
            DocumentSketchId(1),
            Some("3D Sketch3".into()),
            vec![p1],
            Vec::new(),
        )
        .expect("create spatial sketch")
        .with_included_curves(vec![bad])
        .expect_err("expected identical endpoint rejection");
        assert!(err.contains("distinct endpoint identities"));
    }
}
