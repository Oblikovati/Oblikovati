// SPDX-License-Identifier: GPL-2.0-only
//! What connects some curves of a sketch to the other geometry (#4430).

use super::{PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId, SketchError};
use crate::identity::RecipeIdError;
use std::collections::BTreeSet;

impl Sketch2D {
    /// The points that define the entities with these numbers.
    ///
    /// # Example
    /// ```
    /// assert!(oblikovati_sketch::Sketch2D::default().entity_points(&[4]).is_empty());
    /// ```
    pub fn entity_points(&self, entities: &[u64]) -> Vec<SketchEntityId> {
        let entities: Vec<_> = entities.iter().copied().map(SketchEntityId).collect();
        self.points_of(&entities).into_iter().collect()
    }

    /// The points that define `entities`; a point entity defines itself.
    pub(crate) fn points_of(&self, entities: &[SketchEntityId]) -> BTreeSet<SketchEntityId> {
        let mut points = BTreeSet::new();
        self.collect_curve_points(|id| entities.contains(&id), true, &mut points);
        points.extend(entities.iter().filter(|id| self.point(**id).is_ok()));
        points
    }

    /// True when a relation, a driving dimension, or a common point connects `entities` to
    /// geometry that is not in the list. A reference dimension only shows a value.
    pub(crate) fn is_connected_outside(&self, entities: &[SketchEntityId]) -> bool {
        self.has_relation_outside(entities) || self.has_dimension_outside(entities)
    }

    /// True when a relation or a common point connects `entities` to other geometry.
    pub(crate) fn has_relation_outside(&self, entities: &[SketchEntityId]) -> bool {
        self.has_shared_points_with_unselected(entities)
            || !self.outside_relations(entities).is_empty()
    }

    /// True when a driving dimension holds `entities` at a distance from other geometry.
    pub(crate) fn has_dimension_outside(&self, entities: &[SketchEntityId]) -> bool {
        let points = self.points_of(entities);
        let mut dimensions = self.dimensional_constraints();
        dimensions.any(|(row, _)| {
            !self.dimension_is_reference(row.id).unwrap_or(false)
                && self.goes_outside(&row.relation, entities, &points)
        })
    }

    /// Remove the relations between `entities` and other geometry, and give `entities` their own
    /// points where they have common points with other curves.
    pub(crate) fn disconnect(
        &mut self,
        entities: &[SketchEntityId],
        reserve_id: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<(), SketchError> {
        for relation in self.outside_relations(entities) {
            self.remove_geometric_constraint(relation)?;
        }
        self.detach_shared_points(entities, reserve_id).map(drop)
    }

    fn outside_relations(&self, entities: &[SketchEntityId]) -> Vec<SketchConstraintId> {
        let points = self.points_of(entities);
        self.geometric_constraints()
            .filter(|row| self.goes_outside(&row.relation, entities, &points))
            .map(|row| row.id)
            .collect()
    }

    /// The relation has one of `entities` or of their `points`, and also other geometry. A fixed
    /// position is not a part of the selection, thus it is other geometry too.
    fn goes_outside(
        &self,
        relation: &PlanarConstraint,
        entities: &[SketchEntityId],
        points: &BTreeSet<SketchEntityId>,
    ) -> bool {
        use PlanarConstraint as C;
        let operands = match super::relation_shape(relation) {
            Some((_, operands)) => operands,
            None => self.constraint_points(relation).unwrap_or_default(),
        };
        let is_own = |id: &SketchEntityId| entities.contains(id) || points.contains(id);
        let is_fixed = matches!(
            relation,
            C::Fix { .. } | C::FixCircle { .. } | C::Ground { .. }
        );
        operands.iter().any(is_own) && (is_fixed || !operands.iter().all(is_own))
    }
}

#[cfg(test)]
#[path = "outside_relations_tests.rs"]
mod tests;
