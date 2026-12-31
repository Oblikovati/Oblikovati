// SPDX-License-Identifier: GPL-2.0-only
//! The geometry that Fix or a reference holds in its place (#4430).

use super::{PlanarConstraint, Sketch2D, SketchEntityId, entity_geometry};
use std::collections::BTreeSet;

impl Sketch2D {
    /// True when each of `entities` is a reference or has a Fix relation, itself or on all its
    /// points. Geometry that only dimensions hold is not fixed, but a circle with a fixed center
    /// and a size is (tangent-11). `references` are the entities that belong to other objects.
    pub(crate) fn has_only_fixed(
        &self,
        entities: &[SketchEntityId],
        references: &BTreeSet<SketchEntityId>,
    ) -> bool {
        let fixed: BTreeSet<_> = self.fixed_ids().chain(references.iter().copied()).collect();
        let shapes = entity_geometry::catalogue(self);
        let is_fixed = |id: &SketchEntityId| {
            let points = shapes.get(id).map(|shape| shape.points());
            fixed.contains(id)
                || points.is_some_and(|points| holds_all(&fixed, &points))
                || self.is_sized_circle_at(&fixed, *id)
        };
        !entities.is_empty() && entities.iter().all(is_fixed)
    }

    /// A circle has only its center and its radius, thus a fixed center and a size hold all of it.
    fn is_sized_circle_at(&self, fixed: &BTreeSet<SketchEntityId>, id: SketchEntityId) -> bool {
        let is_size = |relation: &PlanarConstraint| match relation {
            PlanarConstraint::Radius { curve, .. } | PlanarConstraint::Diameter { curve, .. } => {
                *curve == id
            }
            _ => false,
        };
        let has_size = self.constraints.iter().any(|row| is_size(&row.relation));
        let circle = self.circle(id);
        circle.is_ok_and(|circle| fixed.contains(&circle.center)) && has_size
    }

    /// The points that a Fix relation holds, itself or through coincident points.
    pub(super) fn held_points(&self) -> BTreeSet<SketchEntityId> {
        let mut held: BTreeSet<_> = self.fixed_ids().collect();
        let circles = self.circles().iter();
        let circles = circles.filter(|circle| held.contains(&circle.id));
        let centers: Vec<_> = circles.map(|circle| circle.center).collect();
        held.extend(centers);
        let mut count = 0;
        while count != held.len() {
            count = held.len();
            for row in &self.constraints {
                if let PlanarConstraint::Coincident { points } = &row.relation
                    && points.iter().any(|point| held.contains(point))
                {
                    held.extend(points);
                }
            }
        }
        held
    }

    fn fixed_ids(&self) -> impl Iterator<Item = SketchEntityId> + '_ {
        self.constraints.iter().flat_map(|row| match &row.relation {
            PlanarConstraint::Fix { point, .. } => vec![*point],
            PlanarConstraint::FixCircle { circle, .. } => vec![*circle],
            PlanarConstraint::Ground { points } => points.iter().map(|point| point.id).collect(),
            _ => Vec::new(),
        })
    }
}

/// A shape with one point, such as a circle, has a size too, thus its point does not hold it.
fn holds_all(fixed: &BTreeSet<SketchEntityId>, points: &[SketchEntityId]) -> bool {
    points.len() > 1 && points.iter().all(|point| fixed.contains(point))
}

#[cfg(test)]
#[path = "fixed_geometry_tests.rs"]
mod tests;
