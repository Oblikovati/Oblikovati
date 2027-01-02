// SPDX-License-Identifier: GPL-2.0-only
//! Associative 3D Silhouette Curve geometry and validation. The host computes the exact outline.
use std::collections::BTreeSet;

use super::SpatialSketch;
use crate::sketch::SketchEntityId;

fn is_false(value: &bool) -> bool {
    !*value
}

/// A curved part of a silhouette.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSilhouetteArc {
    /// The center and the normal of a circle or an arc; `None` for another curve.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub round: Option<[[f64; 3]; 2]>,
    /// Points on the exact curve. The path of a round curve goes counterclockwise about the normal.
    pub path: Vec<[f64; 3]>,
}

/// An associative 3D silhouette curve computed along a solid body's outer boundary for a pull direction.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchSilhouetteCurve {
    pub id: SketchEntityId,
    pub ordinal: u64,
    pub body_name: String,
    pub direction_label: String,
    pub direction: [f64; 3],
    #[serde(default, skip_serializing_if = "is_false")]
    pub exclude_straight_faces: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub exclude_internal_faces: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub excluded_faces: Vec<Vec<u8>>,
    /// The straight parts.
    pub segments: Vec<[[f64; 3]; 2]>,
    /// The curved parts. A file from before #4397 does not have them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub arcs: Vec<SpatialSilhouetteArc>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub construction: bool,
}

impl SpatialSketchSilhouetteCurve {
    /// Validate identity, ordinal, direction vector, and finite silhouette segments.
    pub fn validate(&self) -> Result<(), String> {
        let id = self.id;
        if id.0 == 0 {
            return Err(format!(
                "spatial silhouette curve {id:?}: expected a nonzero identity"
            ));
        }
        if self.ordinal == 0 {
            return Err(format!(
                "spatial silhouette curve {id:?}: expected a nonzero ordinal"
            ));
        }
        if self.body_name.trim().is_empty() {
            return Err(format!(
                "spatial silhouette curve {id:?}: expected a body name"
            ));
        }
        self.validate_direction()?;
        self.validate_shape()
    }

    fn validate_direction(&self) -> Result<(), String> {
        if !self.direction.iter().all(|v| v.is_finite())
            || norm3(self.direction) <= crate::tolerances::DIRECTION_TOL
        {
            return Err(format!(
                "spatial silhouette curve {:?}: expected a finite nonzero direction vector",
                self.id
            ));
        }
        Ok(())
    }

    fn validate_shape(&self) -> Result<(), String> {
        if self.segments.is_empty() && self.arcs.is_empty() {
            return Err(format!(
                "spatial silhouette curve {:?}: expected at least one silhouette segment",
                self.id
            ));
        }
        if let Some(short) = self.arcs.iter().find(|arc| arc.path.len() < 3) {
            return Err(format!(
                "spatial silhouette curve {:?}: curved part {short:?}: expected three or more points",
                self.id
            ));
        }
        self.validate_finite_points()
    }

    fn validate_finite_points(&self) -> Result<(), String> {
        let paths = self.arcs.iter().flat_map(|arc| &arc.path);
        let mut points = self.segments.iter().flatten().chain(paths);
        match points.find(|point| point.iter().any(|v| !v.is_finite())) {
            Some(bad) => Err(format!(
                "spatial silhouette curve {:?}: point {bad:?}: expected finite segment coordinates",
                self.id
            )),
            None => Ok(()),
        }
    }

    /// The polyline of each part, for the picture and for the wire.
    pub(crate) fn paths(&self) -> impl Iterator<Item = Vec<[f64; 3]>> + '_ {
        let lines = self.segments.iter().map(|line| line.to_vec());
        lines.chain(self.arcs.iter().map(|arc| arc.path.clone()))
    }

    /// The points of all paths in pairs, one pair for each straight step, as the wire lists them.
    pub(crate) fn step_points(&self) -> Vec<[f64; 3]> {
        let paths: Vec<_> = self.paths().collect();
        let steps = paths.iter().flat_map(|path| path.array_windows::<2>());
        steps.flatten().copied().collect()
    }

    /// The radius when the full silhouette is one circle or one arc, else 0.
    pub(crate) fn radius(&self) -> f64 {
        match (self.segments.as_slice(), self.arcs.as_slice()) {
            (
                [],
                [
                    SpatialSilhouetteArc {
                        round: Some([center, _]),
                        path,
                    },
                ],
            ) => norm3(std::array::from_fn(|i| path[0][i] - center[i])),
            _ => 0.0,
        }
    }

    /// Browser display label such as `"Silhouette Curve1"`.
    /// Example: the curve with the ordinal 2 is `"Silhouette Curve2"`.
    pub fn display_name(&self) -> String {
        format!("Silhouette Curve{}", self.ordinal)
    }
}

use crate::vec3::norm as norm3;

impl SpatialSketch {
    /// Return all 3D Silhouette Curves in this sketch.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.silhouette_curves(); }
    /// ```
    pub fn silhouette_curves(&self) -> &[SpatialSketchSilhouetteCurve] {
        &self.extended.silhouette_curves
    }

    /// Look up a 3D Silhouette Curve by entity identity.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.silhouette_curve(oblikovati_sketch::SketchEntityId(1)); }
    /// ```
    pub fn silhouette_curve(&self, id: SketchEntityId) -> Option<&SpatialSketchSilhouetteCurve> {
        self.extended.silhouette_curves.iter().find(|c| c.id == id)
    }

    /// Replace Silhouette Curves while preserving all other sketch geometry.
    pub fn with_silhouette_curves(
        mut self,
        silhouette_curves: Vec<SpatialSketchSilhouetteCurve>,
    ) -> Result<Self, String> {
        self.set_validated_silhouette_curves(silhouette_curves)?;
        Ok(self)
    }

    pub(super) fn set_validated_silhouette_curves(
        &mut self,
        silhouette_curves: Vec<SpatialSketchSilhouetteCurve>,
    ) -> Result<(), String> {
        let mut ids: BTreeSet<SketchEntityId> = BTreeSet::new();
        for curve in &silhouette_curves {
            if !ids.insert(curve.id) {
                return Err(format!(
                    "spatial silhouette curve {:?}: expected a unique identity",
                    curve.id
                ));
            }
            curve.validate()?;
        }
        self.extended.silhouette_curves = silhouette_curves;
        Ok(())
    }
}

#[cfg(test)]
#[path = "spatial_sketch_silhouette_tests.rs"]
mod tests;
