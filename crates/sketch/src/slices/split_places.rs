// SPDX-License-Identifier: GPL-2.0-only
//! The places where Split divides a curve, for the marks in the view (#4430).

use crate::{
    kernel::{
        SketchKernelService,
        planar_curve::sketch::{default_split_options, plan_sketch_split},
    },
    sketch::{OwnedSketchGeometry, Sketch2D, SketchEntityId},
};
use oblikovati_foundation::LENGTH_TOLERANCE_CM;

impl Sketch2D {
    /// The places where a click of Split at `point` divides the curve that is nearest to it. The
    /// list is empty when the click divides nothing.
    ///
    /// # Example
    /// ```
    /// let sketch = oblikovati_sketch::Sketch2D::default();
    /// let places = sketch.split_places([0.0; 2], 0.1);
    /// assert!(places.is_empty());
    /// ```
    pub fn split_places(&self, point: [f64; 2], radius: f64) -> Vec<[f64; 2]> {
        let near = SketchKernelService::pick_all_near(self, point, radius);
        let Some(curve) = near.iter().find(|found| found.curve.is_some()) else {
            return Vec::new();
        };
        let options = default_split_options();
        // A curve that Split refuses has no marks; the click tells the reason.
        let plan = plan_sketch_split(self, curve.entity, curve.position, options);
        plan.ok().flatten().map_or_else(Vec::new, |it| it.markers)
    }

    /// True when two lines or arcs end at each of `places`: Split divided a curve there.
    ///
    /// # Example
    /// ```
    /// let sketch = oblikovati_sketch::Sketch2D::default();
    /// assert!(!sketch.is_divided_at(&[[0.0; 2]]));
    /// ```
    pub fn is_divided_at(&self, places: &[[f64; 2]]) -> bool {
        let ends = curve_ends(self);
        let is_here = |end: &[f64; 2], [x, y]: [f64; 2]| {
            (end[0] - x).hypot(end[1] - y) <= LENGTH_TOLERANCE_CM
        };
        let mut places = places.iter();
        places.all(|place| ends.iter().filter(|end| is_here(end, *place)).count() >= 2)
    }
}

fn curve_ends(sketch: &Sketch2D) -> Vec<[f64; 2]> {
    let index = sketch.read_index();
    let ids = index.entity_ids().iter();
    let ends = ids.filter_map(|id| match index.entity(*id).ok()? {
        OwnedSketchGeometry::Line(line) => Some(line.endpoints),
        OwnedSketchGeometry::Arc(arc) => Some([arc.start, arc.end]),
        _ => None,
    });
    let place = |id: SketchEntityId| sketch.point(id).ok().map(|point| point.position);
    ends.flatten().filter_map(place).collect()
}

#[cfg(test)]
#[path = "split_places_tests.rs"]
mod tests;
