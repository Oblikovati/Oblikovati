// SPDX-License-Identifier: GPL-2.0-only
//! The sides and the corners of an image as geometry that a click can find (#4430). An image is no
//! entity of the sketch, thus the tools use this frame in its place.

use super::{PlacedSketch, SketchImage};
use crate::sketch::{Sketch2D, SketchEntityId, SketchError};

/// The first number of the four sides in the geometry of a frame; the corners have 1 to 4.
const FIRST_SIDE: u64 = 5;

impl PlacedSketch {
    /// The visible image with a side at most `radius` from `point`, the nearest one first. All
    /// lengths are in centimeters.
    ///
    /// # Example
    /// ```no_run
    /// fn is_on_a_side(sketch: &oblikovati_sketch::PlacedSketch) -> bool {
    ///     sketch.image_near([1.0, 0.0], 0.1).is_some()
    /// }
    /// ```
    pub fn image_near(&self, point: [f64; 2], radius: f64) -> Option<&SketchImage> {
        let visible = self.images.iter().filter(|image| image.visible);
        let near = visible.map(|image| (image.frame_distance(point), image));
        let nearest = near.min_by(|(first, _), (second, _)| first.total_cmp(second));
        nearest
            .filter(|(distance, _)| *distance <= radius)
            .map(|(_, image)| image)
    }

    /// The corner of a visible image that is nearest to `point`, at most `radius` from it.
    ///
    /// # Example
    /// ```no_run
    /// fn corner(sketch: &oblikovati_sketch::PlacedSketch) -> Option<[f64; 2]> {
    ///     sketch.image_corner_near([1.0, 0.0], 0.1)
    /// }
    /// ```
    pub fn image_corner_near(&self, point: [f64; 2], radius: f64) -> Option<[f64; 2]> {
        let visible = self.images.iter().filter(|image| image.visible);
        let corners = visible.flat_map(SketchImage::outline);
        let near = corners.map(|corner| (distance(corner, point), corner));
        let nearest = near.min_by(|(first, _), (second, _)| first.total_cmp(second));
        nearest
            .filter(|(distance, _)| *distance <= radius)
            .map(|(_, corner)| corner)
    }
}

impl SketchImage {
    /// The distance from `point` to the nearest side. The interior is not a side, thus a click
    /// there does not find the image.
    pub(super) fn frame_distance(&self, point: [f64; 2]) -> f64 {
        let sides = self.boundary_edges().into_iter();
        let distances = sides.map(|side| distance_to_side(point, side));
        distances.fold(f64::INFINITY, f64::min)
    }

    /// The four corners and the four sides, as a sketch that has no other geometry.
    pub(super) fn frame(&self) -> Result<Sketch2D, SketchError> {
        let mut frame = Sketch2D::default();
        for (corner, at) in (1..).zip(self.outline()) {
            frame.add_point(SketchEntityId(corner), at)?;
        }
        for side in 0..4 {
            let ends = [side + 1, (side + 1) % 4 + 1].map(SketchEntityId);
            frame.add_line(SketchEntityId(FIRST_SIDE + side), ends)?;
        }
        Ok(frame)
    }
}

fn distance([x, y]: [f64; 2], [to_x, to_y]: [f64; 2]) -> f64 {
    (x - to_x).hypot(y - to_y)
}

/// The sides of an image are never zero, because an image has a width and a height.
fn distance_to_side(point: [f64; 2], (from, to): ([f64; 2], [f64; 2])) -> f64 {
    let along = [to[0] - from[0], to[1] - from[1]];
    let offset = [point[0] - from[0], point[1] - from[1]];
    let length = along[0] * along[0] + along[1] * along[1];
    let part = ((offset[0] * along[0] + offset[1] * along[1]) / length).clamp(0.0, 1.0);
    distance(
        point,
        [from[0] + along[0] * part, from[1] + along[1] * part],
    )
}

#[cfg(test)]
#[path = "image_frame_tests.rs"]
mod tests;
