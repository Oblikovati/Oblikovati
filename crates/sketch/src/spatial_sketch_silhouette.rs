// SPDX-License-Identifier: GPL-2.0-only
//! Associative 3D Silhouette Curve geometry, face-edge silhouette extraction, and validation.
use std::collections::{BTreeMap, BTreeSet};

use super::SpatialSketch;
use crate::sketch::SketchEntityId;

fn is_false(value: &bool) -> bool {
    !*value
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
    pub segments: Vec<[[f64; 3]; 2]>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub construction: bool,
}

impl SpatialSketchSilhouetteCurve {
    /// Validate identity, ordinal, direction vector, and finite silhouette segments.
    pub fn validate(&self) -> Result<(), String> {
        if self.id.0 == 0 {
            return Err(format!(
                "spatial silhouette curve {:?}: expected a nonzero identity",
                self.id
            ));
        }
        if self.ordinal == 0 {
            return Err(format!(
                "spatial silhouette curve {:?}: expected a nonzero ordinal",
                self.id
            ));
        }
        if self.body_name.trim().is_empty() {
            return Err(format!(
                "spatial silhouette curve {:?}: expected a body name",
                self.id
            ));
        }
        if !self.direction.iter().all(|v| v.is_finite())
            || norm3(self.direction) <= crate::tolerances::DIRECTION_TOL
        {
            return Err(format!(
                "spatial silhouette curve {:?}: expected a finite nonzero direction vector",
                self.id
            ));
        }
        if self.segments.is_empty() {
            return Err(format!(
                "spatial silhouette curve {:?}: expected at least one silhouette segment",
                self.id
            ));
        }
        for seg in &self.segments {
            if !seg.iter().flatten().all(|v| v.is_finite()) {
                return Err(format!(
                    "spatial silhouette curve {:?}: expected finite segment coordinates",
                    self.id
                ));
            }
        }
        Ok(())
    }

    /// Browser display label such as `"Silhouette Curve1"`.
    pub fn display_name(&self) -> String {
        format!("Silhouette Curve{}", self.ordinal)
    }
}

/// One planar or tessellated face's normal and boundary segments for silhouette extraction.
#[derive(Clone, Debug)]
pub struct SilhouetteFaceInput {
    pub key: Vec<u8>,
    pub normal: [f64; 3],
    pub segments: Vec<[[f64; 3]; 2]>,
}

#[derive(Clone, Copy, Default)]
struct EdgeClassification {
    has_front: bool,
    has_back: bool,
    has_straight: bool,
    segment: [[f64; 3]; 2],
}

/// Extract outer silhouette boundary segments for `faces` along `direction`.
pub fn compute_silhouette_segments(
    faces: &[SilhouetteFaceInput],
    direction: [f64; 3],
    exclude_straight_faces: bool,
    _exclude_internal_faces: bool,
    excluded_faces: &[Vec<u8>],
) -> Result<Vec<[[f64; 3]; 2]>, String> {
    let dir_len = norm3(direction);
    if !direction.iter().all(|v| v.is_finite()) || dir_len <= crate::tolerances::DIRECTION_TOL {
        return Err("silhouette curve: direction vector must be finite and nonzero".into());
    }
    let dir = [
        direction[0] / dir_len,
        direction[1] / dir_len,
        direction[2] / dir_len,
    ];
    let mut edges: BTreeMap<([i64; 3], [i64; 3]), EdgeClassification> = BTreeMap::new();
    for face in faces {
        if excluded_faces.iter().any(|ex| ex == &face.key) {
            continue;
        }
        let nlen = norm3(face.normal);
        if nlen <= crate::tolerances::DIRECTION_TOL {
            continue;
        }
        let normal = [
            face.normal[0] / nlen,
            face.normal[1] / nlen,
            face.normal[2] / nlen,
        ];
        let dot = normal[0] * dir[0] + normal[1] * dir[1] + normal[2] * dir[2];
        let is_front = dot > crate::tolerances::COARSE_SOLVER_TOL;
        let is_back = dot < -crate::tolerances::COARSE_SOLVER_TOL;
        let is_straight = !is_front && !is_back;
        if exclude_straight_faces && is_straight {
            continue;
        }
        for &seg in &face.segments {
            let key = canonical_edge_key(seg);
            if key.0 == key.1 {
                continue;
            }
            let entry = edges.entry(key).or_insert_with(|| EdgeClassification {
                segment: seg,
                ..EdgeClassification::default()
            });
            entry.has_front |= is_front;
            entry.has_back |= is_back;
            entry.has_straight |= is_straight;
        }
    }
    let result: Vec<[[f64; 3]; 2]> = edges
        .into_values()
        .filter(|e| e.has_front && (e.has_back || e.has_straight))
        .map(|e| e.segment)
        .collect();
    if result.is_empty() {
        return Err(
            "silhouette curve: no silhouette edges found for the current definition".into(),
        );
    }
    Ok(result)
}

fn canonical_edge_key(seg: [[f64; 3]; 2]) -> ([i64; 3], [i64; 3]) {
    let a = quantize(seg[0]);
    let b = quantize(seg[1]);
    if a <= b { (a, b) } else { (b, a) }
}

fn quantize(p: [f64; 3]) -> [i64; 3] {
    [
        (p[0] * 10_000.0).round() as i64,
        (p[1] * 10_000.0).round() as i64,
        (p[2] * 10_000.0).round() as i64,
    ]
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
