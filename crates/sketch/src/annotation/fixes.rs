// SPDX-License-Identifier: GPL-2.0-only
//! The relations with which the user fixed the items of a sketch (#4430).
use super::relation_marks::is_fix;
use crate::sketch::{PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId};

impl Sketch2D {
    /// The Fix relations that hold one of `items`, in authored order. The grounded point that each
    /// new sketch has at its origin is not one of them, because the user did not fix it.
    /// Example: `let fixes = sketch.fixes_on(&[circle, center]);`.
    pub fn fixes_on(&self, items: &[SketchEntityId]) -> Vec<SketchConstraintId> {
        let rows = self.constraints().iter();
        rows.filter(|row| is_fix(&row.relation) && holds_one(&row.relation, items))
            .map(|row| row.id)
            .collect()
    }
}

fn holds_one(relation: &PlanarConstraint, items: &[SketchEntityId]) -> bool {
    match relation {
        PlanarConstraint::Fix { point, .. } => items.contains(point),
        PlanarConstraint::FixCircle { circle, .. } => items.contains(circle),
        PlanarConstraint::Ground { points } => points.iter().any(|point| items.contains(&point.id)),
        _ => false,
    }
}
