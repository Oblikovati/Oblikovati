// SPDX-License-Identifier: GPL-2.0-only
//! The lines that a spline shows beside its curve, and which the user can pick (#4430).
use super::{SketchSpline2D, SketchSplineKind};
use crate::sketch::{Sketch2D, SketchEntityId};

type Place = [f64; 2];

/// A line beside the curve of a spline is no entity of the sketch, thus it has the identity of its
/// spline and its place in it. A control spline has the segments of its polygon, each from the
/// vertex of that number to the next one. An interpolation spline has a handle at each fit point.
type SplinePart = (SketchEntityId, usize);

impl Sketch2D {
    /// The two ends of a polygon segment or a handle in sketch centimeters; `None` when the
    /// sketch does not have it or hides it.
    /// Example: `sketch.spline_part_line((spline, 0))`.
    pub fn spline_part_line(&self, (spline, index): SplinePart) -> Option<[Place; 2]> {
        let spline = self.spline(spline).ok()?;
        match spline.kind() {
            SketchSplineKind::Control => self.polygon_segment(spline, index),
            SketchSplineKind::Fit { .. } => self.handle_line(spline, index),
        }
    }

    /// The parts at most `radius` from `query`, the nearest one first. An end of an open spline
    /// also offers the handle that is not active yet.
    /// Example: `sketch.spline_parts_near([1.0, 2.0], 0.1)`.
    pub fn spline_parts_near(&self, query: Place, radius: f64) -> Vec<SplinePart> {
        let parts = self.splines.iter().flat_map(|spline| self.parts_of(spline));
        let mut near: Vec<_> = parts
            .filter_map(|(part, line)| Some((part, segment_distance(query, line?))))
            .filter(|(_, distance)| *distance <= radius)
            .collect();
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        near.into_iter().map(|(part, _)| part).collect()
    }

    /// Each part with the line that a pick can touch.
    fn parts_of(&self, spline: &SketchSpline2D) -> Vec<(SplinePart, Option<[Place; 2]>)> {
        let line = |index| match spline.kind() {
            SketchSplineKind::Control => self.polygon_segment(spline, index),
            SketchSplineKind::Fit { .. } => self.touched_handle(spline, index),
        };
        let places = 0..spline.points().len();
        places
            .map(|index| ((spline.id(), index), line(index)))
            .collect()
    }

    fn polygon_segment(&self, spline: &SketchSpline2D, index: usize) -> Option<[Place; 2]> {
        if !spline.polygon_visible() {
            return None;
        }
        let points = spline.points();
        let next = match index + 1 {
            next if next == points.len() && spline.closed() => 0,
            next => next,
        };
        let at = |place: usize| Some(self.point(*points.get(place)?).ok()?.position);
        Some([at(index)?, at(next)?])
    }

    /// The handle goes through its fit point, with the same length on the two sides.
    fn handle_line(&self, spline: &SketchSpline2D, index: usize) -> Option<[Place; 2]> {
        let fit = self.point(*spline.points().get(index)?).ok()?.position;
        let end = match self.spline_handle(spline.id(), index) {
            Ok(handle) => self.point(handle.end()).ok()?.position,
            Err(_not_active) => self.natural_handle_end(spline.id(), index).ok()?,
        };
        Some([[0, 1].map(|axis| 2.0 * fit[axis] - end[axis]), end])
    }

    /// The user does not see a handle that is not active, thus only the end point leads to it.
    fn touched_handle(&self, spline: &SketchSpline2D, index: usize) -> Option<[Place; 2]> {
        if self.spline_handle(spline.id(), index).is_ok() {
            return self.handle_line(spline, index);
        }
        let points = spline.points();
        let is_end = !spline.closed() && (index == 0 || index + 1 == points.len());
        let fit = self.point(points[index]).ok()?.position;
        is_end.then_some([fit, fit])
    }
}

fn segment_distance(query: Place, [from, to]: [Place; 2]) -> f64 {
    let [dx, dy] = [0, 1].map(|axis| to[axis] - from[axis]);
    let [px, py] = [0, 1].map(|axis| query[axis] - from[axis]);
    let size = dx * dx + dy * dy;
    // A segment without a length is one point.
    let share = if size > 0.0 {
        ((px * dx + py * dy) / size).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (px - share * dx).hypot(py - share * dy)
}

#[cfg(test)]
#[path = "part_tests.rs"]
mod tests;
