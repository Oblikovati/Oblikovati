// SPDX-License-Identifier: GPL-2.0-only
//! One more defining point in an authored spline (#4430).
use crate::sketch::{Sketch2D, SketchEntityId, SketchError};
use std::collections::BTreeSet;

/// Where a new defining point goes, and the neighbors that move to keep the shape of the curve.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchSplineInsertion {
    /// The place of the new point in the authored order.
    pub index: usize,
    pub position: [f64; 2],
    pub moved: Vec<(SketchEntityId, [f64; 2])>,
}

impl Sketch2D {
    /// Add one defining point to a spline atomically; the handles stay on their fit points.
    /// Example: `sketch.insert_spline_point(spline, point, &insertion)?`.
    pub fn insert_spline_point(
        &mut self,
        spline: SketchEntityId,
        point: SketchEntityId,
        insertion: &SketchSplineInsertion,
    ) -> Result<(), SketchError> {
        let mut candidate = self.clone();
        candidate.add_defining_point(point, insertion.position)?;
        for (id, position) in &insertion.moved {
            candidate.set_position(*id, *position)?;
        }
        candidate.adopt_spline_point(spline, point, insertion.index)?;
        *self = Self::from_recipe(&candidate.recipe())?;
        Ok(())
    }

    fn adopt_spline_point(
        &mut self,
        spline: SketchEntityId,
        point: SketchEntityId,
        index: usize,
    ) -> Result<(), SketchError> {
        let points = &mut self.spline_mut(spline)?.points;
        let count = points.len();
        if !(1..=count).contains(&index) {
            return Err(SketchError::Definition(format!(
                "spline {spline:?} insertion place {index}: expected 1 to {count}"
            )));
        }
        points.insert(index, point);
        let handles = self.spline_handles.iter_mut();
        handles
            .filter(|handle| handle.parent == spline && handle.fit_index >= index)
            .for_each(|handle| handle.fit_index += 1);
        Ok(())
    }

    /// True when only the shape of `spline` depends on the defining point `point`.
    pub(crate) fn spline_vertex_is_free(
        &self,
        spline: SketchEntityId,
        point: SketchEntityId,
    ) -> bool {
        let used_once = self
            .spline(spline)
            .is_ok_and(|authored| authored.points.iter().filter(|id| **id == point).count() == 1);
        let mut shared = BTreeSet::new();
        self.collect_curve_points(|id| id != spline, true, &mut shared);
        let held = self.constraints.iter().any(|constraint| {
            // A relation that cannot name its points can hold this one.
            let points = self.constraint_points(&constraint.relation);
            points.map_or(true, |points| points.contains(&point))
        });
        used_once && !shared.contains(&point) && !held
    }
}

#[cfg(test)]
#[path = "insertion_tests.rs"]
mod tests;
