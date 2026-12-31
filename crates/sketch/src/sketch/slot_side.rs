// SPDX-License-Identifier: GPL-2.0-only
//! The inner side of an arc slot, which has the radius zero when the width is twice the radius.
//!
//! The side stays an arc of the slot: a smaller width must open it again (#4430).
use super::{PlanarConstraint, Sketch2D, SketchArc2D, SketchEntityId};
use std::collections::BTreeMap;

/// The curves that touch each arc in a tangency.
type Tangents = BTreeMap<SketchEntityId, Vec<SketchEntityId>>;

/// The inner side of a slot, and the centers of its two caps in the order of the side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SlotInnerSide {
    pub(super) arc: SketchArc2D,
    pub(super) cap_centers: [SketchEntityId; 2],
}

impl Sketch2D {
    /// The arc is the inner side of a slot, and its radius is exactly zero. It is no curve then:
    /// a reader of curves leaves it out, and the two caps meet in the center.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchEntityId};
    /// assert!(!Sketch2D::default().is_collapsed_slot_side(SketchEntityId(1)));
    /// ```
    pub fn is_collapsed_slot_side(&self, id: SketchEntityId) -> bool {
        let found = self.arcs.iter().find(|arc| arc.id == id);
        found.is_some_and(|arc| self.is_shrunk(arc) && self.is_inner_side(arc))
    }

    fn is_inner_side(&self, arc: &SketchArc2D) -> bool {
        self.inner_side(arc, &self.arc_tangents()).is_some()
    }

    /// The solver gives a joint of the caps the same bits as the center, thus the test is exact.
    fn is_shrunk(&self, arc: &SketchArc2D) -> bool {
        let place = |id| self.point(id).ok().map(|point| point.position);
        place(arc.center).is_some() && [arc.start, arc.end].map(place) == [place(arc.center); 2]
    }

    /// The center of each collapsed side with its two ends: they are one point of the profile.
    pub(super) fn collapsed_side_joints(&self) -> Vec<[SketchEntityId; 2]> {
        let shrunk = self.arcs.iter().filter(|arc| self.is_shrunk(arc));
        let sides = shrunk.filter(|arc| self.is_inner_side(arc));
        sides
            .flat_map(|arc| [arc.start, arc.end].map(|end| [arc.center, end]))
            .collect()
    }

    /// Each inner side of a slot of the sketch.
    pub(super) fn slot_inner_sides(&self) -> Vec<SlotInnerSide> {
        let tangents = self.arc_tangents();
        if tangents.is_empty() {
            return Vec::new();
        }
        let sides = self.arcs.iter();
        sides
            .filter_map(|arc| self.inner_side(arc, &tangents))
            .collect()
    }

    fn arc_tangents(&self) -> Tangents {
        let mut tangents = Tangents::new();
        for constraint in &self.constraints {
            if let PlanarConstraint::CircularTangent { curves, .. } = constraint.relation {
                let [first, second] = curves;
                tangents.entry(first).or_default().push(second);
                tangents.entry(second).or_default().push(first);
            }
        }
        tangents
    }

    /// Two caps join this side to a larger arc with the same center.
    fn inner_side(&self, side: &SketchArc2D, tangents: &Tangents) -> Option<SlotInnerSide> {
        let touching = tangents.get(&side.id).filter(|curves| curves.len() >= 2)?;
        let cap_at = |joint| {
            let mut curves = touching.iter().filter_map(|&id| self.arc(id).ok());
            curves.find(|cap| [cap.start, cap.end].contains(&joint))
        };
        let (first, last) = (cap_at(side.start)?, cap_at(side.end)?);
        let across = tangents.get(&last.id)?;
        let mut others = tangents.get(&first.id)?.iter();
        others.find(|id| across.contains(id) && self.is_outside(**id, side))?;
        Some(SlotInnerSide {
            arc: *side,
            cap_centers: [first.center, last.center],
        })
    }

    fn is_outside(&self, other: SketchEntityId, side: &SketchArc2D) -> bool {
        let other = self.arc(other).ok();
        other.is_some_and(|other| other.center == side.center && self.is_wider(other, side))
    }

    fn is_wider(&self, outer: &SketchArc2D, inner: &SketchArc2D) -> bool {
        let reach = |arc: &SketchArc2D| {
            let [center, start] = [arc.center, arc.start].map(|id| self.point(id).ok());
            let (center, start) = (center?.position, start?.position);
            Some((start[0] - center[0]).hypot(start[1] - center[1]))
        };
        reach(outer) > reach(inner)
    }
}

#[cfg(test)]
#[path = "slot_side_tests.rs"]
mod tests;
