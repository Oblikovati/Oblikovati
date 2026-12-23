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
