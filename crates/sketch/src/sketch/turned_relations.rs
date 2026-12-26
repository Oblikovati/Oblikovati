// SPDX-License-Identifier: GPL-2.0-only
//! The relations that a rotation of the selected geometry makes false (#4436).
//!
//! A line that is horizontal can not stay horizontal when the user turns it. If the relation
//! stays, the solver turns the line back or makes it shorter. The user asked for the rotation,
//! thus these relations go. The undo step of the rotation gives them back.

use super::{LineRelation, PlanarConstraint, Sketch2D, SketchEntityId};

/// tol:angular — a turn this near to a half turn keeps the direction of each line.
const HALF_TURN_SINE: f64 = 1.0e-12;

impl Sketch2D {
    /// Remove the direction relations that the turn of `entities` and their `points` breaks.
    pub(super) fn release_turned_relations(
        &mut self,
        entities: &[SketchEntityId],
        points: &[SketchEntityId],
        radians: f64,
    ) {
        if radians.sin().abs() <= HALF_TURN_SINE {
            return;
        }
        let rows = self.geometric_constraints();
        let broken = rows.filter(|row| self.is_broken_by_turn(&row.relation, entities, points));
        let broken: Vec<_> = broken.map(|row| row.id).collect();
        self.constraints.retain(|row| !broken.contains(&row.id));
    }

    fn is_turned(&self, line: &SketchEntityId, points: &[SketchEntityId]) -> bool {
        let ends = self.line(*line).map(|line| line.endpoints);
        ends.is_ok_and(|ends| ends.iter().all(|end| points.contains(end)))
    }

    fn is_broken_by_turn(
        &self,
        relation: &PlanarConstraint,
        entities: &[SketchEntityId],
        points: &[SketchEntityId],
    ) -> bool {
        use PlanarConstraint as C;
        let turned = |line| self.is_turned(line, points);
        match relation {
            C::LineHorizontal { line } | C::LineVertical { line } => turned(line),
            C::Horizontal { points: pair } | C::Vertical { points: pair } => {
                pair.iter().all(|point| points.contains(point))
            }
            C::EllipseAxisAlignment { ellipse, .. } => entities.contains(ellipse),
            C::Lines { lines, relation } => {
                *relation != LineRelation::EqualLength && turned(&lines[0]) != turned(&lines[1])
            }
            _ => false,
        }
    }
}
