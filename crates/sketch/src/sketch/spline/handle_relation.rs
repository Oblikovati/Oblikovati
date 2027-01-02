// SPDX-License-Identifier: GPL-2.0-only
//! The handle of a fit point as an operand of a relation (#4430).
use crate::sketch::{Sketch2D, SketchEntityId, relation_shape};

impl Sketch2D {
    /// The end point of the active handle whose line is at most `radius` from `query`, the nearest
    /// one first. A handle is no entity, thus a relation holds it by this point.
    /// Example: `sketch.handle_near([1.0, 2.0], 0.1)`.
    pub fn handle_near(&self, query: [f64; 2], radius: f64) -> Option<SketchEntityId> {
        let parts = self.spline_parts_near(query, radius).into_iter();
        let mut active = parts.filter_map(|(parent, index)| self.spline_handle(parent, index).ok());
        active.next().map(|handle| handle.end())
    }

    /// The fit point and the end point of the handle with the end `end`; `None` for another point.
    pub(crate) fn handle_points(&self, end: SketchEntityId) -> Option<[SketchEntityId; 2]> {
        let handle = self.spline_handles.iter().find(|it| it.end() == end)?;
        let parent = self.spline(handle.parent()).ok()?;
        Some([*parent.points().get(handle.fit_index())?, end])
    }

    /// Remove the relations of a handle that is not active now. The user cannot see its end.
    pub(super) fn remove_handle_relations(&mut self, end: SketchEntityId) {
        self.constraints.retain(|row| {
            let shape = relation_shape(&row.relation);
            !shape.is_some_and(|(_, entities)| entities.contains(&end))
        });
    }
}

#[cfg(test)]
#[path = "handle_relation_tests.rs"]
mod tests;
