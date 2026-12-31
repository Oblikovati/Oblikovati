// SPDX-License-Identifier: GPL-2.0-only
//! Changes of the shape of a curve that keep its identity. A projection makes them when its source
//! changes (#4430).

use super::{Sketch2D, SketchEllipse2D, SketchEntityId, SketchError};

impl Sketch2D {
    /// Give an ellipse a new major direction and new radii at the same center.
    pub(crate) fn set_ellipse_frame(
        &mut self,
        id: SketchEntityId,
        axis: [f64; 2],
        radii: [f64; 2],
    ) -> Result<(), SketchError> {
        let shape = SketchEllipse2D::new(id, self.ellipse(id)?.center(), axis, radii)?;
        let mut owned = self.ellipses.iter_mut();
        if let Some(ellipse) = owned.find(|ellipse| ellipse.id() == id) {
            *ellipse = shape;
        }
        Ok(())
    }

    /// Replace a circle with an ellipse that has its identity and its center. An error, without a
    /// change, tells that a relation or a pattern needs the circle.
    pub(crate) fn turn_circle_to_ellipse(
        &mut self,
        id: SketchEntityId,
        axis: [f64; 2],
        radii: [f64; 2],
    ) -> Result<(), SketchError> {
        let shape = SketchEllipse2D::new(id, self.circle(id)?.center, axis, radii)?;
        let mut trial = self.clone();
        trial.circles.retain(|circle| circle.id != id);
        trial.ellipses.push(shape);
        for row in &trial.constraints {
            trial.validate_constraint_relation(&row.relation)?;
        }
        *self = Self::from_recipe(&trial.recipe())?;
        Ok(())
    }

    /// Set the direction from the start to the end of an arc; the result is true for a change.
    pub(crate) fn set_arc_direction(
        &mut self,
        id: SketchEntityId,
        counter_clockwise: bool,
    ) -> Result<bool, SketchError> {
        let changed = self.arc(id)?.counter_clockwise != counter_clockwise;
        let mut owned = self.arcs.iter_mut();
        if let Some(arc) = owned.find(|arc| arc.id == id) {
            arc.counter_clockwise = counter_clockwise;
        }
        Ok(changed)
    }

    /// Delete the points that no curve and no relation uses.
    pub(crate) fn delete_loose_points(
        &mut self,
        points: impl Iterator<Item = SketchEntityId>,
    ) -> Result<(), SketchError> {
        let mut used = std::collections::BTreeSet::new();
        self.collect_curve_points(|_| true, true, &mut used);
        for row in &self.constraints {
            used.extend(self.constraint_points(&row.relation)?);
        }
        let loose: Vec<_> = points.filter(|point| !used.contains(point)).collect();
        self.delete_entities(&loose).map(drop)
    }
}

#[cfg(test)]
#[path = "projected_curve_tests.rs"]
mod tests;
