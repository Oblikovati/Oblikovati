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
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.included_curves(); }
    /// ```
    pub fn included_curves(&self) -> &[SpatialSketchIncludedCurve] {
        &self.extended.included_curves
    }

    /// Look up an included curve by entity identity.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.included_curve(oblikovati_sketch::SketchEntityId(1)); }
    /// ```
    pub fn included_curve(&self, id: SketchEntityId) -> Option<&SpatialSketchIncludedCurve> {
        self.extended.included_curves.iter().find(|c| c.id == id)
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
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: oblikovati_sketch::Sketch3D) { let _ = s.with_points_and_included_curves(vec![], vec![]); }
    /// ```
    pub fn with_points_and_included_curves(
        mut self,
        points: Vec<SpatialSketchPoint>,
        included_curves: Vec<SpatialSketchIncludedCurve>,
    ) -> Result<Self, String> {
        self.points = points;
        self.extended.included_curves = included_curves;
        self.rebuild_validated()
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
        self.extended.included_curves = included_curves;
        Ok(())
    }
}

#[cfg(test)]
#[path = "spatial_sketch_include_tests.rs"]
mod tests;
