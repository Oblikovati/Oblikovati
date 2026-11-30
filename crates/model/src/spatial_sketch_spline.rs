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

/// A 3D control-vertex spline referencing an ordered sequence of control points in the same sketch.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchControlVertexSpline {
    pub id: SketchEntityId,
    pub control_vertices: Vec<SketchEntityId>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub construction: bool,
    #[serde(default = "default_true", skip_serializing_if = "is_true")]
    pub polygon_visible: bool,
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

    /// Return the interior control vertices (excluding start and end endpoints).
    pub fn interior_control_vertices(&self) -> &[SketchEntityId] {
        if self.control_vertices.len() <= 2 {
            &[]
        } else {
            &self.control_vertices[1..self.control_vertices.len() - 1]
        }
    }

    /// Evaluate `segments + 1` points along the clamped open-uniform B-spline curve.
    pub fn sample_points(&self, positions: &[[f64; 3]], segments: usize) -> Vec<[f64; 3]> {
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

    /// Replace points and splines while preserving all other sketch entities.
    pub fn with_splines_and_points(
        self,
        points: Vec<SpatialSketchPoint>,
        splines: Vec<SpatialSketchControlVertexSpline>,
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
            self.constraints,
            self.axis_constraints,
            self.length_annotations,
            self.radius_annotations,
            self.visible,
        )
    }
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
            let alpha = if denom.abs() > 1e-12 {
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
