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
        validate_one_tangent(rel, line_ids, arc_ids, spline_ids)?;
    }
    Ok(())
}

fn validate_one_tangent(
    rel: &SpatialSketchTangentConstraint,
    line_ids: &BTreeSet<SketchEntityId>,
    arc_ids: &BTreeSet<SketchEntityId>,
    spline_ids: &BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    let (id, sp, conn) = (rel.id, rel.spline, rel.connected_curve);
    if !spline_ids.contains(&sp) {
        return Err(format!(
            "spatial tangent constraint {id:?} spline {sp:?}: expected a spline in the same sketch"
        ));
    }
    require_connected_curve(id, sp, conn, [line_ids, arc_ids, spline_ids])
}

fn require_connected_curve(
    id: SketchEntityId,
    sp: SketchEntityId,
    conn: SketchEntityId,
    sets: [&BTreeSet<SketchEntityId>; 3],
) -> Result<(), String> {
    if conn == sp || !sets.iter().any(|s| s.contains(&conn)) {
        return Err(format!(
            "spatial tangent constraint {id:?} ({sp:?}, {conn:?}): expected a distinct connected curve in the same sketch"
        ));
    }
    Ok(())
}

use crate::vec3::dot as dot3;

use crate::vec3::norm as norm3;

fn normalize3(v: [f64; 3], label: &str) -> Result<[f64; 3], String> {
    let len = norm3(v);
    if !len.is_finite() || len < crate::tolerances::DIRECTION_TOL {
        return Err(format!("3D tangent: {label} has degenerate length"));
    }
    Ok([v[0] / len, v[1] / len, v[2] / len])
}

/// Rotate the free endpoint of a connected line around `shared` so it is tangent to `tangent_dir`,
/// preserving the shared connection point, line length, and closest half-line direction.
/// Example: `align_line_tangent_to_spline_endpoint(shared, free_end, tangent_dir)?`.
pub fn align_line_tangent_to_spline_endpoint(
    shared: [f64; 3],
    free_end: [f64; 3],
    tangent_dir: [f64; 3],
) -> Result<[f64; 3], String> {
    let (seg_dir, seg_len) = checked_segment_dir(shared, free_end)?;
    let unit_t = normalize3(tangent_dir, "tangent direction")?;
    let sign = if dot3(seg_dir, unit_t) < 0.0 {
        -1.0
    } else {
        1.0
    };
    Ok(crate::vec3::add(
        shared,
        crate::vec3::scale(unit_t, sign * seg_len),
    ))
}

fn checked_segment_dir(shared: [f64; 3], free_end: [f64; 3]) -> Result<([f64; 3], f64), String> {
    if [shared, free_end].iter().flatten().any(|v| !v.is_finite()) {
        return Err("3D tangent: non-finite line endpoint coordinates".into());
    }
    let seg_dir = crate::vec3::sub(free_end, shared);
    let seg_len = norm3(seg_dir);
    if !seg_len.is_finite() || seg_len < crate::tolerances::DIRECTION_TOL {
        return Err("3D tangent: connected line has degenerate length".into());
    }
    Ok((seg_dir, seg_len))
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
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.tangent_constraints(); }
    /// ```
    pub fn tangent_constraints(&self) -> &[SpatialSketchTangentConstraint] {
        &self.extra_constraints.tangent_constraints
    }

    /// Replace points and tangent constraints while preserving all other sketch geometry.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: oblikovati_sketch::Sketch3D) { let _ = s.with_points_and_tangent_constraints(vec![], vec![]); }
    /// ```
    pub fn with_points_and_tangent_constraints(
        mut self,
        points: Vec<SpatialSketchPoint>,
        tangent_constraints: Vec<SpatialSketchTangentConstraint>,
    ) -> Result<Self, String> {
        self.points = points;
        self.extra_constraints.tangent_constraints = tangent_constraints;
        self.rebuild_core_validated()
    }
}
