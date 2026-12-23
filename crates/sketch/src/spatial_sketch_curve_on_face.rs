// SPDX-License-Identifier: GPL-2.0-only
//! Associative 3D Curve On Face geometry, interpolating spline evaluation, and validation.
use std::collections::BTreeSet;

use super::{SpatialSketch, SpatialSketchPoint, spline::catmull_rom};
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

/// A smooth Catmull-Rom curve through `fits`. An open curve starts and ends in the direction of
/// its first and last chord.
fn smooth_through(fits: &[[f64; 3]], closed: bool) -> Vec<[f64; 3]> {
    let count = fits.len();
    let is_loop = closed && count >= 3;
    let mut knots = fits.to_vec();
    if is_loop {
        knots.insert(0, fits[count - 1]);
        knots.extend([fits[0], fits[1]]);
    } else {
        knots.insert(0, beyond(fits[0], fits[1]));
        knots.push(beyond(fits[count - 1], fits[count - 2]));
    }
    let steps = 0..SPAN_SEGMENTS;
    let spans = knots.array_windows().flat_map(|&[a, b, c, d]| {
        let at = steps.clone().map(|step| step as f64 / SPAN_SEGMENTS as f64);
        at.map(move |t| catmull_rom(a, b, c, d, t))
    });
    let end = if is_loop { fits[0] } else { fits[count - 1] };
    spans.chain([end]).collect()
}

/// The point on the other side of `end`, as far away as `inner`.
fn beyond(end: [f64; 3], inner: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|axis| 2.0 * end[axis] - inner[axis])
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
        if positions.len() <= 2 {
            return Some(positions);
        }
        Some(smooth_through(&positions, curve.closed))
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
