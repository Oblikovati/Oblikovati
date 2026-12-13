// SPDX-License-Identifier: GPL-2.0-only
//! 3D spatial sketch Smooth (G2) curvature-continuity constraint and alignment math.
use std::collections::BTreeSet;

use super::{SpatialSketch, SpatialSketchPoint};
use crate::sketch::SketchEntityId;

fn is_false(value: &bool) -> bool {
    !*value
}

/// A 3D Smooth (G2) relation constraining a spatial control-vertex spline to a connected curve.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchSmoothConstraint {
    pub id: SketchEntityId,
    pub spline: SketchEntityId,
    pub connected_curve: SketchEntityId,
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
}

use crate::vec3::dot as dot3;

use crate::vec3::sub as sub3;

use crate::vec3::add as add3;

use crate::vec3::scale as scale3;

use crate::vec3::norm as norm3;

fn normalize3(v: [f64; 3], label: &str) -> Result<[f64; 3], String> {
    if !v.iter().all(|c| c.is_finite()) {
        return Err(format!(
            "3D smooth (G2): {label} has non-finite coordinates"
        ));
    }
    let len = norm3(v);
    if !len.is_finite() || len < crate::tolerances::DIRECTION_TOL {
        return Err(format!("3D smooth (G2): {label} has degenerate length"));
    }
    Ok([v[0] / len, v[1] / len, v[2] / len])
}

/// Align a clamped open-uniform 3D B-spline's endpoint control vertices for G2 curvature continuity.
///
/// `target_tangent` is the desired unit direction pointing into the spline from the shared endpoint.
/// `target_curvature` is the desired 3D curvature vector (zero for a connected line, or inward
/// `radial_unit / radius` for a connected arc).
/// Example: `align_spline_cv_smooth_g2(&positions, false, [1.0, 0.0, 0.0], [0.0, 0.0, 0.0])?`.
pub fn align_spline_cv_smooth_g2(
    positions: &[[f64; 3]],
    at_end: bool,
    target_tangent: [f64; 3],
    target_curvature: [f64; 3],
) -> Result<Vec<[f64; 3]>, String> {
    let n = positions.len();
    if n < 3 {
        return Err("3D smooth (G2): spline requires at least 3 control vertices".into());
    }
    if !positions.iter().all(|p| p.iter().all(|c| c.is_finite()))
        || !target_curvature.iter().all(|c| c.is_finite())
    {
        return Err("3D smooth (G2): non-finite spline or curvature coordinates".into());
    }
    let unit_t = normalize3(target_tangent, "target tangent")?;
    let mut out = positions.to_vec();
    let (i0, i1, i2) = if at_end {
        (n - 1, n - 2, n - 3)
    } else {
        (0, 1, 2)
    };
    let p0 = out[i0];
    let v01 = sub3(out[i1], p0);
    let d1 = norm3(v01).max(1e-3);
    let sign = if dot3(v01, unit_t) < 0.0 { -1.0 } else { 1.0 };
    let t_dir = scale3(unit_t, sign);
    let p1 = add3(p0, scale3(t_dir, d1));
    out[i1] = p1;

    // Clamped open-uniform B-spline knot intervals at the endpoint:
    // degree p = min(3, n - 1), interior = n - (p + 1), h1 = u_{p+1}, h2 = u_{p+2}.
    let degree = 3.min(n - 1);
    let interior = n.saturating_sub(degree + 1);
    let h1 = 1.0 / (interior + 1) as f64;
    let h2 = if interior >= 1 { 2.0 * h1 } else { 1.0 };
    let ratio = (degree as f64 / (degree - 1) as f64) * (h2 / h1);

    // Project target curvature orthogonal to t_dir so G1 is preserved.
    let k_dot_t = dot3(target_curvature, t_dir);
    let k_perp = sub3(target_curvature, scale3(t_dir, k_dot_t));
    let v12 = sub3(out[i2], p1);
    let proj_t = dot3(v12, t_dir).max(d1 * 0.25);
    let normal_offset = scale3(k_perp, ratio * d1 * d1);
    out[i2] = add3(add3(p1, scale3(t_dir, proj_t)), normal_offset);
    Ok(out)
}

impl SpatialSketch {
    /// Return all 3D Smooth (G2) constraints in this sketch.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.smooth_constraints(); }
    /// ```
    pub fn smooth_constraints(&self) -> &[SpatialSketchSmoothConstraint] {
        &self.extended.smooth_constraints
    }

    /// Replace Smooth (G2) constraints while preserving all other sketch geometry.
    pub fn with_smooth_constraints(
        mut self,
        smooth_constraints: Vec<SpatialSketchSmoothConstraint>,
    ) -> Result<Self, String> {
        self.set_validated_smooth_constraints(smooth_constraints)?;
        Ok(self)
    }

    /// Replace points and Smooth (G2) constraints while preserving all other sketch geometry.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: oblikovati_sketch::Sketch3D) { let _ = s.with_points_and_smooth_constraints(vec![], vec![]); }
    /// ```
    pub fn with_points_and_smooth_constraints(
        mut self,
        points: Vec<SpatialSketchPoint>,
        smooth_constraints: Vec<SpatialSketchSmoothConstraint>,
    ) -> Result<Self, String> {
        self.points = points;
        self.extended.smooth_constraints = smooth_constraints;
        self.rebuild_validated()
    }

    pub(super) fn set_validated_smooth_constraints(
        &mut self,
        smooth_constraints: Vec<SpatialSketchSmoothConstraint>,
    ) -> Result<(), String> {
        let curve_ids = self.smooth_curve_sets();
        let mut ids = BTreeSet::new();
        for rel in &smooth_constraints {
            validate_smooth_constraint(rel, &curve_ids, &mut ids)?;
        }
        self.extended.smooth_constraints = smooth_constraints;
        Ok(())
    }

    fn smooth_curve_sets(&self) -> (BTreeSet<SketchEntityId>, BTreeSet<SketchEntityId>) {
        let splines: BTreeSet<_> = self.splines.iter().map(|s| s.id).collect();
        let all_curves: BTreeSet<_> = self
            .lines
            .iter()
            .map(|l| l.id)
            .chain(self.arcs.iter().map(|a| a.id))
            .chain(splines.iter().copied())
            .collect();
        (splines, all_curves)
    }
}

fn validate_smooth_constraint(
    rel: &SpatialSketchSmoothConstraint,
    curve_sets: &(BTreeSet<SketchEntityId>, BTreeSet<SketchEntityId>),
    ids: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    if rel.id.0 == 0 || !ids.insert(rel.id) {
        return Err(format!(
            "spatial smooth constraint {:?}: expected a unique nonzero identity",
            rel.id
        ));
    }
    validate_smooth_curve_link(rel, &curve_sets.0, &curve_sets.1)
}

fn validate_smooth_curve_link(
    rel: &SpatialSketchSmoothConstraint,
    spline_ids: &BTreeSet<SketchEntityId>,
    all_curves: &BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    if !spline_ids.contains(&rel.spline) {
        return Err(format!(
            "spatial smooth constraint {:?} spline {:?}: expected a spline in the same sketch",
            rel.id, rel.spline
        ));
    }
    if !all_curves.contains(&rel.connected_curve) || rel.connected_curve == rel.spline {
        return Err(format!(
            "spatial smooth constraint {:?} ({:?}, {:?}): expected a distinct connected curve in the same sketch",
            rel.id, rel.spline, rel.connected_curve
        ));
    }
    Ok(())
}

#[cfg(test)]
#[path = "spatial_sketch_smooth_tests.rs"]
mod tests;
