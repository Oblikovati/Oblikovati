// SPDX-License-Identifier: GPL-2.0-only
//! The change of an equation curve that is in the sketch (#4430).

use super::{
    Sketch2D, SketchEntityId, SketchEquationCurve2D, SketchEquationCurveInput, SketchError,
    evaluate_sketch_equation_curve,
    wire_shapes_helpers::{build_equation_curve, validate_equation_eval},
};
use crate::parameter::ParameterCollection;

type Ends = Option<[SketchEntityId; 2]>;

impl Sketch2D {
    /// Give the curve `id` the equations of `input`. The curve keeps its identity, its number, its
    /// place, and its ends, thus the relations on the ends stay. The sketch stays unchanged when the
    /// equations give no curve.
    pub(crate) fn redefine_equation_curve(
        &mut self,
        id: SketchEntityId,
        input: SketchEquationCurveInput,
        parameters: &ParameterCollection<u64>,
        mut alloc: impl FnMut() -> Result<SketchEntityId, SketchError>,
    ) -> Result<(), SketchError> {
        let before = self.equation_curve(id)?.clone();
        let input = SketchEquationCurveInput {
            offset: before.offset,
            rotation_deg: before.rotation_deg,
            ..input
        };
        let found = evaluate_sketch_equation_curve(&input, parameters);
        validate_equation_eval(&input, &found)?;
        let ends = self.redefined_ends(&before, (&found.samples, found.closed), &mut alloc)?;
        let curve = build_equation_curve((id, before.ordinal), input, (ends, found.samples));
        self.replace_equation_curve(curve)?;
        self.remove_lost_ends(before.endpoints.filter(|_| ends.is_none()))
    }

    /// Move the ends of an open curve. A closed curve that opens gets new ends.
    fn redefined_ends(
        &mut self,
        before: &SketchEquationCurve2D,
        (samples, closed): (&[[f64; 2]], bool),
        alloc: &mut impl FnMut() -> Result<SketchEntityId, SketchError>,
    ) -> Result<Ends, SketchError> {
        let (Some([start, end]), false, [first, .., last]) = (before.endpoints, closed, samples)
        else {
            return Ok(self.equation_endpoints(samples, closed, alloc)?.0);
        };
        self.set_position(start, *first)?;
        self.set_position(end, *last)?;
        Ok(before.endpoints)
    }

    /// A curve that closes has no ends. An end that a different curve uses stays in the sketch.
    fn remove_lost_ends(&mut self, lost: Ends) -> Result<(), SketchError> {
        for point in lost.into_iter().flatten() {
            if !self.is_used_by_a_curve(point) {
                self.delete_entities(&[point])?;
            }
        }
        Ok(())
    }

    fn is_used_by_a_curve(&self, point: SketchEntityId) -> bool {
        let others = self.entity_ids().iter().filter(|id| **id != point);
        let used = self.defining_points_of(others.map(|id| id.0));
        used.contains(&point.0)
    }
}

#[cfg(test)]
#[path = "equation_curve_edit_tests.rs"]
mod tests;
