// SPDX-License-Identifier: GPL-2.0-only
//! Associative 3D Curve On Face geometry, interpolating spline evaluation, and validation.
use std::collections::BTreeSet;

use super::{SpatialSketch, SpatialSketchPoint};
use crate::sketch::SketchEntityId;

/// Chords between two fit points; the 3D splines of a sweep have the same number.
const SPAN_SEGMENTS: usize = 24;

fn is_false(value: &bool) -> bool {
    !*value
}

/// An associative 3D spline curve constrained to lie on a solid model face.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchCurveOnFace {
    pub id: SketchEntityId,
    pub ordinal: u64,
    pub face_index: usize,
    pub fit_points: Vec<SketchEntityId>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub closed: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub link_broken: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub construction: bool,
}

impl SpatialSketchCurveOnFace {
    /// Validate fit point count and that every fit point exists in the same spatial sketch.
    pub fn validate(&self, points: &BTreeSet<SketchEntityId>) -> Result<(), String> {
        if self.id.0 == 0 {
            return Err(format!(
                "spatial curve on face {:?}: expected a nonzero identity",
                self.id
            ));
        }
        if self.ordinal == 0 {
            return Err(format!(
                "spatial curve on face {:?}: expected a nonzero ordinal",
                self.id
            ));
        }
        if self.fit_points.len() < 2 {
            return Err(format!(
                "spatial curve on face {:?}: expected at least 2 fit points",
                self.id
            ));
        }
        for &pt in &self.fit_points {
            if !points.contains(&pt) {
                return Err(format!(
                    "spatial curve on face {:?} fit point {pt:?}: expected a point in the same sketch",
                    self.id
                ));
            }
        }
        Ok(())
    }

    /// Browser display label such as `"Curve On Face1"`.
    pub fn display_name(&self) -> String {
        format!("Curve On Face{}", self.ordinal)
    }

    /// Exact structural comparison for persistence and round-trip tests.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self == other
    }
}

/// Return `true` when any two consecutive points are within `tol` distance of each other.
pub fn has_adjoining_duplicate_points(positions: &[[f64; 3]], tol: f64) -> bool {
    let tol_sq = tol * tol;
    positions.windows(2).any(|pair| {
        let dx = pair[0][0] - pair[1][0];
        let dy = pair[0][1] - pair[1][1];
        let dz = pair[0][2] - pair[1][2];
        dx * dx + dy * dy + dz * dz <= tol_sq
    })
}

/// Evaluate a smooth interpolating Catmull-Rom spline passing through `positions`.
pub fn sample_curve_on_face(
    positions: &[[f64; 3]],
    closed: bool,
    segments_per_span: usize,
) -> Vec<[f64; 3]> {
    let n = positions.len();
    if n < 2 {
        return positions.to_vec();
    }
    let steps = segments_per_span.max(4);
    let span_count = if closed && n >= 3 { n } else { n - 1 };
    let mut out = Vec::with_capacity(span_count * steps + 1);
    for span in 0..span_count {
        let p1 = positions[span];
        let p2 = positions[(span + 1) % n];
        let p0 = if span > 0 {
            positions[span - 1]
        } else if closed && n >= 3 {
            positions[n - 1]
        } else {
            [
                2.0 * p1[0] - p2[0],
                2.0 * p1[1] - p2[1],
                2.0 * p1[2] - p2[2],
            ]
        };
        let p3 = if span + 2 < n {
            positions[span + 2]
        } else if closed && n >= 3 {
            positions[(span + 2) % n]
        } else {
            [
                2.0 * p2[0] - p1[0],
                2.0 * p2[1] - p1[1],
                2.0 * p2[2] - p1[2],
            ]
        };
        let start_step = usize::from(span > 0);
        for s in start_step..=steps {
            let t = s as f64 / steps as f64;
            out.push(catmull_rom(p0, p1, p2, p3, t));
        }
    }
    out
}

fn catmull_rom(p0: [f64; 3], p1: [f64; 3], p2: [f64; 3], p3: [f64; 3], t: f64) -> [f64; 3] {
    let t2 = t * t;
    let t3 = t2 * t;
    let mut out = [0.0; 3];
    for i in 0..3 {
        out[i] = 0.5
            * ((2.0 * p1[i])
                + (-p0[i] + p2[i]) * t
                + (2.0 * p0[i] - 5.0 * p1[i] + 4.0 * p2[i] - p3[i]) * t2
                + (-p0[i] + 3.0 * p1[i] - 3.0 * p2[i] + p3[i]) * t3);
    }
    out
}

impl SpatialSketch {
    /// Return all 3D Curves On Face in this sketch.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.curves_on_face(); }
    /// ```
    pub fn curves_on_face(&self) -> &[SpatialSketchCurveOnFace] {
        &self.extended.curves_on_face
    }

    /// Look up a 3D Curve On Face by entity identity.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.curve_on_face(oblikovati_sketch::SketchEntityId(1)); }
    /// ```
    pub fn curve_on_face(&self, id: SketchEntityId) -> Option<&SpatialSketchCurveOnFace> {
        self.extended.curves_on_face.iter().find(|c| c.id == id)
    }

    /// Resolve all fit point positions for a Curve On Face in order.
    pub fn curve_on_face_positions(
        &self,
        curve: &SpatialSketchCurveOnFace,
    ) -> Option<Vec<[f64; 3]>> {
        curve
            .fit_points
            .iter()
            .map(|&id| self.point(id).map(|pt| pt.position))
            .collect()
    }

    /// The smooth curve through the fit points. The display and the sweep use the same points,
    /// thus the path of a sweep is the curve in the picture. `None` when a fit point is missing.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) {
    ///     let _ = s.curve_on_face_samples(&s.curves_on_face()[0]);
    /// }
    /// ```
    pub fn curve_on_face_samples(&self, curve: &SpatialSketchCurveOnFace) -> Option<Vec<[f64; 3]>> {
        let positions = self.curve_on_face_positions(curve)?;
        // Two points make an exact straight line, which needs no samples.
        if positions.len() == 2 {
            return Some(positions);
        }
        Some(sample_curve_on_face(
            &positions,
            curve.closed,
            SPAN_SEGMENTS,
        ))
    }

    /// Replace Curves On Face while preserving all other sketch geometry.
    pub fn with_curves_on_face(
        mut self,
        curves_on_face: Vec<SpatialSketchCurveOnFace>,
    ) -> Result<Self, String> {
        self.set_validated_curves_on_face(curves_on_face)?;
        Ok(self)
    }

    /// Replace points and Curves On Face while preserving all other sketch geometry.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: oblikovati_sketch::Sketch3D) { let _ = s.with_points_and_curves_on_face(vec![], vec![]); }
    /// ```
    pub fn with_points_and_curves_on_face(
        mut self,
        points: Vec<SpatialSketchPoint>,
        curves_on_face: Vec<SpatialSketchCurveOnFace>,
    ) -> Result<Self, String> {
        self.points = points;
        self.extended.curves_on_face = curves_on_face;
        self.rebuild_validated()
    }

    pub fn length_annotations(&self) -> &[super::SpatialSketchLengthAnnotation] {
        &self.length_annotations
    }
    pub fn radius_annotations(&self) -> &[super::SpatialSketchRadiusAnnotation] {
        &self.radius_annotations
    }
    pub fn radius_annotation(
        &self,
        id: SketchEntityId,
    ) -> Option<&super::SpatialSketchRadiusAnnotation> {
        self.radius_annotations.iter().find(|ann| ann.id == id)
    }
    pub fn helix(&self, id: SketchEntityId) -> Option<&super::SpatialSketchHelix> {
        self.helices.iter().find(|helix| helix.id == id)
    }

    /// Replace the sketch's points and helical curves while preserving all other geometry.
    pub fn with_helices_and_points(
        mut self,
        points: Vec<super::SpatialSketchPoint>,
        helices: Vec<super::SpatialSketchHelix>,
    ) -> Result<Self, String> {
        self.points = points;
        self.helices = helices;
        self.rebuild_validated()
    }

    /// Populate this 3D sketch with a single helical curve without exposing `SpatialSketchHelix`.
    #[allow(clippy::too_many_arguments)]
    pub fn with_single_helix(
        self,
        id: SketchEntityId,
        axis_start: [f64; 3],
        axis_end: [f64; 3],
        start_point: [f64; 3],
        diameter: f64,
        pitch: f64,
        revolutions: f64,
    ) -> Result<Self, String> {
        let helix = super::SpatialSketchHelix {
            id,
            axis_start,
            axis_end,
            start_point,
            diameter,
            pitch,
            revolutions,
            taper_radians: 0.0,
            clockwise: false,
            start_angle_radians: 0.0,
            construction: false,
            endpoints: None,
        };
        self.with_helices_and_points(Vec::new(), vec![helix])
    }

    /// Return `(origin, tangent)` at the start or end of helix `id`.
    pub fn helix_endpoint(
        &self,
        id: SketchEntityId,
        at_end: bool,
    ) -> Result<([f64; 3], [f64; 3]), String> {
        self.helix(id)
            .ok_or_else(|| format!("missing helix {id:?}"))?
            .endpoint(at_end)
    }
    pub fn visible(&self) -> bool {
        self.visible
    }

    pub(super) fn set_validated_curves_on_face(
        &mut self,
        curves_on_face: Vec<SpatialSketchCurveOnFace>,
    ) -> Result<(), String> {
        let point_ids: BTreeSet<SketchEntityId> = self.points.iter().map(|p| p.id).collect();
        let mut ids: BTreeSet<SketchEntityId> = BTreeSet::new();
        for curve in &curves_on_face {
            if !ids.insert(curve.id) {
                return Err(format!(
                    "spatial curve on face {:?}: expected a unique identity",
                    curve.id
                ));
            }
            curve.validate(&point_ids)?;
        }
        self.extended.curves_on_face = curves_on_face;
        Ok(())
    }
}

#[cfg(test)]
#[path = "spatial_sketch_curve_on_face_tests.rs"]
mod tests;
