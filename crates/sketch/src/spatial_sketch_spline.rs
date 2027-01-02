// SPDX-License-Identifier: GPL-2.0-only
//! 3D spatial control-vertex spline geometry, B-spline evaluation, and validation.
use std::collections::BTreeSet;

use super::SpatialSketch;
use crate::sketch::SketchEntityId;
#[path = "spatial_sketch_spline_eval.rs"]
mod handle_eval;
use handle_eval::{sample_bspline_with_handles, sample_interpolation_spline_with_handles};

fn is_false(value: &bool) -> bool {
    !*value
}

fn default_true() -> bool {
    true
}

fn is_true(value: &bool) -> bool {
    *value
}

/// Whether a 3D spline is authored by control vertices (B-spline) or interpolated through fit points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SpatialSplineKind {
    #[default]
    ControlVertex,
    Interpolation,
}

impl SpatialSplineKind {
    fn is_control_vertex(&self) -> bool {
        matches!(self, Self::ControlVertex)
    }
}

/// A persisted tangent handle on a 3D spline fit point.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSplineHandle {
    pub id: SketchEntityId,
    pub spline: SketchEntityId,
    pub fit_point_index: usize,
    pub tangent: [f64; 3],
    pub weight: f64,
}

/// A 3D control-vertex or interpolation spline referencing an ordered sequence of points in the same sketch.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchControlVertexSpline {
    pub id: SketchEntityId,
    pub control_vertices: Vec<SketchEntityId>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub construction: bool,
    #[serde(default = "default_true", skip_serializing_if = "is_true")]
    pub polygon_visible: bool,
    #[serde(default, skip_serializing_if = "SpatialSplineKind::is_control_vertex")]
    pub kind: SpatialSplineKind,
}

impl SpatialSketchControlVertexSpline {
    /// Validate vertex count and that every control vertex exists in the same spatial sketch.
    pub fn validate(&self, points: &BTreeSet<SketchEntityId>) -> Result<(), String> {
        if self.control_vertices.len() < 3 {
            return Err(format!(
                "spatial control-vertex spline {:?}: expected at least 3 control vertices",
                self.id
            ));
        }
        for &vertex in &self.control_vertices {
            if !points.contains(&vertex) {
                return Err(format!(
                    "spatial control-vertex spline {:?} vertex {vertex:?}: expected a point in the same sketch",
                    self.id
                ));
            }
        }
        Ok(())
    }

    /// Return true when this spline is an interpolation spline rather than a control-vertex spline.
    pub fn is_interpolation(&self) -> bool {
        self.kind == SpatialSplineKind::Interpolation
    }

    /// Return the interior control vertices (excluding start and end endpoints).
    pub fn interior_control_vertices(&self) -> &[SketchEntityId] {
        if self.control_vertices.len() <= 2 {
            &[]
        } else {
            &self.control_vertices[1..self.control_vertices.len() - 1]
        }
    }

    /// Evaluate `segments + 1` points along the spline curve (open-uniform B-spline or Catmull-Rom interpolation).
    pub fn sample_points(&self, positions: &[[f64; 3]], segments: usize) -> Vec<[f64; 3]> {
        self.sample_points_with_handles(positions, &[], segments)
    }

    /// Evaluate `segments + 1` points along the spline curve, applying any active tangent handles
    /// attached to this spline.
    ///
    /// # Examples
    /// ```ignore
    /// let handle = SpatialSplineHandle {
    ///     id: SketchEntityId(20),
    ///     spline: spline.id,
    ///     fit_point_index: 0,
    ///     tangent: [0.0, 1.0, 0.0],
    ///     weight: 1.0,
    /// };
    /// let pts = [[0.0, 0.0, 0.0], [5.0, 5.0, 0.0], [10.0, 0.0, 0.0]];
    /// let sampled = spline.sample_points_with_handles(&pts, &[handle], 16);
    /// assert!(sampled.len() >= 9);
    /// ```
    pub fn sample_points_with_handles(
        &self,
        positions: &[[f64; 3]],
        handles: &[SpatialSplineHandle],
        segments: usize,
    ) -> Vec<[f64; 3]> {
        let active: Vec<SpatialSplineHandle> = handles
            .iter()
            .copied()
            .filter(|h| h.spline == self.id)
            .collect();
        if self.kind == SpatialSplineKind::Interpolation {
            return sample_interpolation_spline_with_handles(positions, &active, segments);
        }
        if active.is_empty() {
            return sample_bspline_curve(positions, segments);
        }
        sample_bspline_with_handles(positions, &active, segments)
    }

    /// Exact structural comparison for persistence and round-trip tests.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self == other
    }
}

impl SpatialSketch {
    /// Return all 3D control-vertex splines in this sketch.
    pub fn splines(&self) -> &[SpatialSketchControlVertexSpline] {
        &self.splines
    }

    /// Look up a 3D control-vertex spline by entity identity.
    pub fn spline(&self, id: SketchEntityId) -> Option<&SpatialSketchControlVertexSpline> {
        self.splines.iter().find(|spline| spline.id == id)
    }

    /// Return all persisted 3D spline tangent handles in this sketch.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.spline_handles(); }
    /// ```
    pub fn spline_handles(&self) -> &[SpatialSplineHandle] {
        &self.extended.spline_handles
    }

    pub(super) fn set_validated_spline_handles(
        &mut self,
        handles: Vec<SpatialSplineHandle>,
    ) -> Result<(), String> {
        let mut ids = BTreeSet::new();
        for handle in &handles {
            validate_spline_handle(handle, &self.splines, &mut ids)?;
        }
        self.extended.spline_handles = handles;
        Ok(())
    }

    /// Resolve all control vertex positions for a spline in order.
    pub fn spline_control_positions(
        &self,
        spline: &SpatialSketchControlVertexSpline,
    ) -> Option<Vec<[f64; 3]>> {
        spline
            .control_vertices
            .iter()
            .map(|&id| self.point(id).map(|pt| pt.position))
            .collect()
    }

    /// Evaluate `segments + 1` points along `spline`, incorporating any active tangent handles
    /// stored in `extended.spline_handles`.
    ///
    /// # Examples
    /// ```no_run
    /// fn sample(sketch: &oblikovati_sketch::Sketch3D) {
    ///     if let Some(spline) = sketch.splines().first() {
    ///         let _ = sketch.sample_spline_points(spline, 24);
    ///     }
    /// }
    /// ```
    pub fn sample_spline_points(
        &self,
        spline: &SpatialSketchControlVertexSpline,
        segments: usize,
    ) -> Option<Vec<[f64; 3]>> {
        let positions = self.spline_control_positions(spline)?;
        Some(spline.sample_points_with_handles(&positions, &self.extended.spline_handles, segments))
    }

    /// Return true when `point_id` is an interior vertex of a spline whose control polygon is hidden
    /// and is not exposed by any other visible curve endpoint or free point.
    pub fn is_hidden_spline_interior_vertex(&self, point_id: SketchEntityId) -> bool {
        let is_hidden_interior = self
            .splines
            .iter()
            .any(|s| !s.polygon_visible && s.interior_control_vertices().contains(&point_id));
        is_hidden_interior && !self.is_exposed_by_visible_geometry(point_id)
    }

    fn is_exposed_by_visible_geometry(&self, point_id: SketchEntityId) -> bool {
        let on_spline = self.splines.iter().any(|s| {
            s.control_vertices.first() == Some(&point_id)
                || s.control_vertices.last() == Some(&point_id)
                || (s.polygon_visible && s.interior_control_vertices().contains(&point_id))
        });
        on_spline
            || self.lines.iter().any(|l| l.endpoints.contains(&point_id))
            || self
                .arcs
                .iter()
                .any(|a| [a.center, a.start, a.end].contains(&point_id))
            || self.center_points.contains(&point_id)
    }
}

/// Evaluate `segments + 1` points along a clamped open-uniform B-spline curve.
pub fn sample_bspline_curve(positions: &[[f64; 3]], segments: usize) -> Vec<[f64; 3]> {
    let n = positions.len();
    if n < 2 {
        return positions.to_vec();
    }
    let degree = 3.min(n - 1);
    let knots = clamped_uniform_knots(n, degree);
    let count = segments.max(8);
    (0..=count)
        .map(|idx| {
            let t = idx as f64 / count as f64;
            evaluate_bspline(positions, degree, &knots, t)
        })
        .collect()
}

pub(super) fn catmull_rom(
    p0: [f64; 3],
    p1: [f64; 3],
    p2: [f64; 3],
    p3: [f64; 3],
    t: f64,
) -> [f64; 3] {
    let t2 = t * t;
    let t3 = t2 * t;
    let mut out = [0.0; 3];
    for c in 0..3 {
        out[c] = 0.5
            * ((2.0 * p1[c])
                + (-p0[c] + p2[c]) * t
                + (2.0 * p0[c] - 5.0 * p1[c] + 4.0 * p2[c] - p3[c]) * t2
                + (-p0[c] + 3.0 * p1[c] - 3.0 * p2[c] + p3[c]) * t3);
    }
    out
}

fn clamped_uniform_knots(n: usize, degree: usize) -> Vec<f64> {
    let m = n + degree + 1;
    let interior = n.saturating_sub(degree + 1);
    let mut knots = Vec::with_capacity(m);
    knots.extend(std::iter::repeat_n(0.0, degree + 1));
    for i in 1..=interior {
        knots.push(i as f64 / (interior + 1) as f64);
    }
    knots.extend(std::iter::repeat_n(1.0, degree + 1));
    knots
}

fn evaluate_bspline(positions: &[[f64; 3]], degree: usize, knots: &[f64], t: f64) -> [f64; 3] {
    if t <= 0.0 {
        return positions[0];
    }
    if t >= 1.0 {
        return positions[positions.len() - 1];
    }
    let span = find_knot_span(knots, positions.len(), degree, t);
    let mut d: Vec<[f64; 3]> = (0..=degree).map(|j| positions[span - degree + j]).collect();
    for r in 1..=degree {
        de_boor_step(&mut d, knots, span, degree, r, t);
    }
    d[degree]
}

fn find_knot_span(knots: &[f64], n: usize, degree: usize, t: f64) -> usize {
    (degree..n)
        .find(|&i| t >= knots[i] && t < knots[i + 1])
        .unwrap_or(degree)
}

fn de_boor_step(d: &mut [[f64; 3]], knots: &[f64], span: usize, degree: usize, r: usize, t: f64) {
    for j in (r..=degree).rev() {
        let (left, right) = (knots[j + span - degree], knots[j + 1 + span - r]);
        let denom = right - left;
        let alpha = if denom.abs() > crate::tolerances::PARAMETRIC_TOL {
            (t - left) / denom
        } else {
            0.0
        };
        d[j] = [0, 1, 2].map(|c| (1.0 - alpha) * d[j - 1][c] + alpha * d[j][c]);
    }
}

fn validate_spline_handle(
    handle: &SpatialSplineHandle,
    splines: &[SpatialSketchControlVertexSpline],
    ids: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    if handle.id.0 == 0 || !ids.insert(handle.id) {
        return Err(format!(
            "spatial spline handle {:?}: expected a unique nonzero identity",
            handle.id
        ));
    }
    validate_spline_handle_target(handle, splines)?;
    validate_spline_handle_vector(handle)
}

fn validate_spline_handle_target(
    handle: &SpatialSplineHandle,
    splines: &[SpatialSketchControlVertexSpline],
) -> Result<(), String> {
    let Some(spline) = splines.iter().find(|s| s.id == handle.spline) else {
        return Err(format!(
            "spatial spline handle {:?} spline {:?}: expected an existing spline",
            handle.id, handle.spline
        ));
    };
    if handle.fit_point_index >= spline.control_vertices.len() {
        return Err(format!(
            "spatial spline handle {:?} fit_point_index {}: expected < {}",
            handle.id,
            handle.fit_point_index,
            spline.control_vertices.len()
        ));
    }
    Ok(())
}

fn validate_spline_handle_vector(handle: &SpatialSplineHandle) -> Result<(), String> {
    let t = handle.tangent;
    let len = (t[0] * t[0] + t[1] * t[1] + t[2] * t[2]).sqrt();
    if !t.iter().all(|v| v.is_finite()) || len <= crate::tolerances::PARAMETRIC_TOL {
        return Err(format!(
            "spatial spline handle {:?} tangent {t:?}: expected finite nonzero vector",
            handle.id
        ));
    }
    if !handle.weight.is_finite() || handle.weight <= 0.0 {
        return Err(format!(
            "spatial spline handle {:?} weight {}: expected finite positive number",
            handle.id, handle.weight
        ));
    }
    Ok(())
}

pub(super) fn align_handles_to_axis(
    handles: &mut [SpatialSplineHandle],
    entity: SketchEntityId,
    axis: super::SpatialAxis,
) -> f64 {
    use super::SpatialAxis;
    let target = match axis {
        SpatialAxis::X => [1.0, 0.0, 0.0],
        SpatialAxis::Y => [0.0, 1.0, 0.0],
        SpatialAxis::Z => [0.0, 0.0, 1.0],
        _ => return 0.0,
    };
    handles
        .iter_mut()
        .filter(|h| h.spline == entity || h.id == entity)
        .map(|h| align_one_handle(h, target))
        .fold(0.0, f64::max)
}

fn align_one_handle(handle: &mut SpatialSplineHandle, target: [f64; 3]) -> f64 {
    let t = handle.tangent;
    let sign = if t[0] * target[0] + t[1] * target[1] + t[2] * target[2] < 0.0 {
        -1.0
    } else {
        1.0
    };
    let aligned = [target[0] * sign, target[1] * sign, target[2] * sign];
    let err =
        ((t[0] - aligned[0]).powi(2) + (t[1] - aligned[1]).powi(2) + (t[2] - aligned[2]).powi(2))
            .sqrt();
    handle.tangent = aligned;
    err
}

#[cfg(test)]
#[path = "spatial_sketch_spline_tests.rs"]
mod tests;
