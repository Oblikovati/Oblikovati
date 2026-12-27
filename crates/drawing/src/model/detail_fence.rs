// SPDX-License-Identifier: GPL-2.0-only
//! The fence of a detail on the sheet, and the detail whose fence is near a point (#4434).

use super::{DetailFenceShape, DrawingBaseViewDefinition, DrawingDetailSpec, DrawingDocument};

type Point = [f64; 2];

impl DrawingDetailSpec {
    /// The middle of the fence; `parent` is the center of the parent.
    pub(crate) fn fence_center(&self, parent: Point) -> Point {
        [0, 1].map(|k| parent[k] + self.fence_center_mm[k])
    }

    /// The distance from the middle of the fence to its line in a unit direction.
    pub(crate) fn fence_reach(&self, along: Point) -> f64 {
        let [width, height] = self.fence_extents_mm;
        match self.fence_shape {
            DetailFenceShape::Circular => width,
            // A direction that is square to a side never comes to that side.
            DetailFenceShape::Rectangular => (width / along[0].abs()).min(height / along[1].abs()),
        }
    }

    /// The distance from a point to the line of the fence.
    fn gap_to_fence(&self, parent: Point, at: Point) -> f64 {
        let center = self.fence_center(parent);
        let from = [0, 1].map(|k| (at[k] - center[k]).abs());
        let half = self.fence_extents_mm;
        if self.fence_shape == DetailFenceShape::Circular {
            return (from[0].hypot(from[1]) - half[0]).abs();
        }
        let over = [0, 1].map(|k| from[k] - half[k]);
        let is_inside = over[0] <= 0.0 && over[1] <= 0.0;
        if is_inside {
            return (-over[0]).min(-over[1]);
        }
        over[0].max(0.0).hypot(over[1].max(0.0))
    }
}

impl DrawingDocument {
    /// The detail of the active sheet whose fence is nearest to a point.
    ///
    /// # Example
    /// ```
    /// let drawing = oblikovati_drawing::DrawingDocument::new();
    /// assert!(drawing.detail_with_fence_at([10.0, 10.0], 2.0).is_none());
    /// ```
    pub fn detail_with_fence_at(
        &self,
        at_mm: [f64; 2],
        reach_mm: f64,
    ) -> Option<&DrawingBaseViewDefinition> {
        self.nearest_callout(reach_mm, |view, parent| {
            Some(view.detail.as_ref()?.gap_to_fence(parent, at_mm))
        })
    }
}

#[cfg(test)]
#[path = "detail_fence_tests.rs"]
mod tests;
