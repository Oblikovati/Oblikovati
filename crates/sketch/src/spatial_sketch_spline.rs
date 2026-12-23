// SPDX-License-Identifier: GPL-2.0-only
//! 3D spatial control-vertex spline geometry, B-spline evaluation, and validation.
use std::collections::BTreeSet;

use super::{SpatialSketch, SpatialSketchPoint};
use crate::sketch::SketchEntityId;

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
        if self.kind == SpatialSplineKind::Interpolation {
            return sample_interpolation_spline(positions, segments);
        }
        sample_bspline_curve(positions, segments)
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

    /// Return true when `point_id` is an interior vertex of a spline whose control polygon is hidden
    /// and is not exposed by any other visible curve endpoint or free point.
    pub fn is_hidden_spline_interior_vertex(&self, point_id: SketchEntityId) -> bool {
        let is_hidden_interior = self
            .splines
            .iter()
            .any(|s| !s.polygon_visible && s.interior_control_vertices().contains(&point_id));
        if !is_hidden_interior {
            return false;
        }
        let visible_elsewhere = self.splines.iter().any(|s| {
            s.control_vertices.first() == Some(&point_id)
                || s.control_vertices.last() == Some(&point_id)
                || (s.polygon_visible && s.interior_control_vertices().contains(&point_id))
        }) || self
            .lines
            .iter()
            .any(|l| l.endpoints[0] == point_id || l.endpoints[1] == point_id)
            || self
                .arcs
                .iter()
                .any(|a| a.center == point_id || a.start == point_id || a.end == point_id)
            || self.center_points.contains(&point_id);
        !visible_elsewhere
    }

    /// Replace points and splines while preserving all other sketch entities.
    pub fn with_splines_and_points(
        self,
        points: Vec<SpatialSketchPoint>,
        splines: Vec<SpatialSketchControlVertexSpline>,
    ) -> Result<Self, String> {
        let constraints = self.constraints.clone();
        self.with_splines_points_and_constraints(points, splines, constraints)
    }

    /// Replace points, splines, and coincident constraints while preserving all other sketch entities.
    pub fn with_splines_points_and_constraints(
        self,
        points: Vec<SpatialSketchPoint>,
        splines: Vec<SpatialSketchControlVertexSpline>,
        constraints: Vec<super::SpatialSketchCoincident>,
    ) -> Result<Self, String> {
        Self::with_complete_spatial_geometry(
            self.id,
            self.name,
            points,
            self.lines,
            self.arcs,
            splines,
            self.center_points,
            self.helices,
            constraints,
            self.axis_constraints,
            self.length_annotations,
            self.radius_annotations,
            self.visible,
        )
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

/// Evaluate a smooth Catmull-Rom interpolation spline passing through every point in `positions`.
pub fn sample_interpolation_spline(positions: &[[f64; 3]], segments: usize) -> Vec<[f64; 3]> {
    let n = positions.len();
    if n < 2 {
        return positions.to_vec();
    }
    let spans = n - 1;
    let per_span = (segments / spans).max(4);
    let mut out = Vec::with_capacity(spans * per_span + 1);
    for i in 0..spans {
        let p0 = positions[i.saturating_sub(1)];
        let p1 = positions[i];
        let p2 = positions[i + 1];
        let p3 = positions[(i + 2).min(n - 1)];
        let start = usize::from(i > 0);
        for s in start..=per_span {
            let t = s as f64 / per_span as f64;
            out.push(catmull_rom(p0, p1, p2, p3, t));
        }
    }
    out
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
    let n = positions.len();
    if t <= 0.0 {
        return positions[0];
    }
    if t >= 1.0 {
        return positions[n - 1];
    }
    let mut span = degree;
    for i in degree..n {
        if t >= knots[i] && t < knots[i + 1] {
            span = i;
            break;
        }
    }
    let mut d: Vec<[f64; 3]> = (0..=degree).map(|j| positions[span - degree + j]).collect();
    for r in 1..=degree {
        for j in (r..=degree).rev() {
            let left = knots[j + span - degree];
            let right = knots[j + 1 + span - r];
            let denom = right - left;
            let alpha = if denom.abs() > crate::tolerances::PARAMETRIC_TOL {
                (t - left) / denom
            } else {
                0.0
            };
            let prev = d[j - 1];
            let curr = d[j];
            d[j] = [
                (1.0 - alpha) * prev[0] + alpha * curr[0],
                (1.0 - alpha) * prev[1] + alpha * curr[1],
                (1.0 - alpha) * prev[2] + alpha * curr[2],
            ];
        }
    }
    d[degree]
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
    let spline = splines
        .iter()
        .find(|s| s.id == handle.spline)
        .ok_or_else(|| {
            format!(
                "spatial spline handle {:?} spline {:?}: expected an existing spline",
                handle.id, handle.spline
            )
        })?;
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
