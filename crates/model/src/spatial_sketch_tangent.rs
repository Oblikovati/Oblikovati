// SPDX-License-Identifier: GPL-2.0-only
//! 3D spatial sketch Tangent constraint representation, validation, and alignment math.
use std::collections::BTreeSet;

use super::{SpatialSketch, SpatialSketchPoint};
use crate::sketch::SketchEntityId;

fn is_false(value: &bool) -> bool {
    !*value
}

/// A 3D Tangent relation constraining a spatial control-vertex spline to a connected curve.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchTangentConstraint {
    pub id: SketchEntityId,
    pub spline: SketchEntityId,
    pub connected_curve: SketchEntityId,
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
}

/// Validate 3D Tangent constraints: unique nonzero IDs, a spline, and a distinct curve in the same sketch.
pub(super) fn validate_tangent_constraints(
    tangent_constraints: &[SpatialSketchTangentConstraint],
    line_ids: &BTreeSet<SketchEntityId>,
    arc_ids: &BTreeSet<SketchEntityId>,
    spline_ids: &BTreeSet<SketchEntityId>,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    for rel in tangent_constraints {
        if rel.id.0 == 0 || !identities.insert(rel.id) {
            return Err(format!(
                "spatial tangent constraint {:?}: expected a unique nonzero identity",
                rel.id
            ));
        }
        if !spline_ids.contains(&rel.spline) {
            return Err(format!(
                "spatial tangent constraint {:?} spline {:?}: expected a spline in the same sketch",
                rel.id, rel.spline
            ));
        }
        let curve_valid = line_ids.contains(&rel.connected_curve)
            || arc_ids.contains(&rel.connected_curve)
            || spline_ids.contains(&rel.connected_curve);
        if !curve_valid || rel.connected_curve == rel.spline {
            return Err(format!(
                "spatial tangent constraint {:?} ({:?}, {:?}): expected a distinct connected curve in the same sketch",
                rel.id, rel.spline, rel.connected_curve
            ));
        }
    }
    Ok(())
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm3(v: [f64; 3]) -> f64 {
    dot3(v, v).sqrt()
}

fn normalize3(v: [f64; 3], label: &str) -> Result<[f64; 3], String> {
    let len = norm3(v);
    if !len.is_finite() || len < 1e-9 {
        return Err(format!("3D tangent: {label} has degenerate length"));
    }
    Ok([v[0] / len, v[1] / len, v[2] / len])
}

/// Compute the outward unit tangent vector of a clamped open-uniform control-vertex B-spline
/// at its start (`at_end == false`) or end (`at_end == true`) endpoint.
/// Example: `spline_endpoint_tangent(&positions, true)?`.
pub fn spline_endpoint_tangent(positions: &[[f64; 3]], at_end: bool) -> Result<[f64; 3], String> {
    if positions.len() < 2 {
        return Err("3D tangent: spline requires at least two control vertices".into());
    }
    let dir = if at_end {
        let last = positions[positions.len() - 1];
        let prev = positions[positions.len() - 2];
        [last[0] - prev[0], last[1] - prev[1], last[2] - prev[2]]
    } else {
        let first = positions[0];
        let next = positions[1];
        [first[0] - next[0], first[1] - next[1], first[2] - next[2]]
    };
    normalize3(dir, "spline endpoint tangent")
}

/// Rotate the free endpoint of a connected line around `shared` so it is tangent to `tangent_dir`,
/// preserving the shared connection point, line length, and closest half-line direction.
/// Example: `align_line_tangent_to_spline_endpoint(shared, free_end, tangent_dir)?`.
pub fn align_line_tangent_to_spline_endpoint(
    shared: [f64; 3],
    free_end: [f64; 3],
    tangent_dir: [f64; 3],
) -> Result<[f64; 3], String> {
    if !shared.iter().all(|v| v.is_finite()) || !free_end.iter().all(|v| v.is_finite()) {
        return Err("3D tangent: non-finite line endpoint coordinates".into());
    }
    let seg_dir = [
        free_end[0] - shared[0],
        free_end[1] - shared[1],
        free_end[2] - shared[2],
    ];
    let seg_len = norm3(seg_dir);
    if !seg_len.is_finite() || seg_len < 1e-9 {
        return Err("3D tangent: connected line has degenerate length".into());
    }
    let unit_t = normalize3(tangent_dir, "tangent direction")?;
    let sign = if dot3(seg_dir, unit_t) < 0.0 {
        -1.0
    } else {
        1.0
    };
    Ok([
        shared[0] + sign * unit_t[0] * seg_len,
        shared[1] + sign * unit_t[1] * seg_len,
        shared[2] + sign * unit_t[2] * seg_len,
    ])
}

/// Rotate a spline's endpoint-adjacent control vertex around `shared` to align with a fixed
/// connected line's direction while preserving distance from `shared`.
/// Example: `align_spline_cv_tangent_to_line(shared, adjacent_cv, line_dir)?`.
pub fn align_spline_cv_tangent_to_line(
    shared: [f64; 3],
    adjacent_cv: [f64; 3],
    line_dir: [f64; 3],
) -> Result<[f64; 3], String> {
    align_line_tangent_to_spline_endpoint(shared, adjacent_cv, line_dir)
}

impl SpatialSketch {
    /// Return all 3D Tangent constraints in this sketch.
    pub fn tangent_constraints(&self) -> &[SpatialSketchTangentConstraint] {
        &self.tangent_constraints
    }

    /// Replace points and tangent constraints while preserving all other sketch geometry.
    pub fn with_points_and_tangent_constraints(
        self,
        points: Vec<SpatialSketchPoint>,
        tangent_constraints: Vec<SpatialSketchTangentConstraint>,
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
            tangent_constraints,
            self.length_annotations,
            self.radius_annotations,
            self.visible,
        )
    }
}
