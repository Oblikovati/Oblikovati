// SPDX-License-Identifier: GPL-2.0-only
//! The translucent green fill of the plane that a relation uses (#4405).

use super::constraint_ops::{first_line_endpoints, set_camera_view};
use crate::{
    steps::{
        drawing::frame_probe::{RgbaImage, capture_framebuffer},
        shell::live_controls,
    },
    world::BddWorld,
};

/// From here no origin plane is on edge.
const EYE: [f64; 3] = [9.0, 7.0, 12.0];
/// Each step in pixels between two samples.
const STEP: usize = 8;
/// How much the green channel is above the two others. The background is almost grey.
const GREENER: i32 = 15;
/// The plane is a surface, and a line or the icon of an axis is not: one sample of 50 or more.
const PART: usize = 50;

/// Turn the view to the plane, and see its fill.
///
/// # Example
/// `green_plane::is_shown(world, sketch)`
pub(super) fn is_shown(world: &mut BddWorld, sketch: i64) {
    let (start, end) = first_line_endpoints(world, sketch);
    let middle: [f64; 3] = std::array::from_fn(|axis| f64::midpoint(start[axis], end[axis]));
    let eye = std::array::from_fn(|axis| middle[axis] + EYE[axis]);
    set_camera_view(world, eye, middle, "relation-plane");
    live_controls::eventually("green plane", || {
        let [green, all] = green_samples(&capture_framebuffer(world));
        let message = || format!("expected 1 of {PART} samples or more, got {green} of {all}");
        (green * PART >= all).then_some(()).ok_or_else(message)
    });
}

/// The number of green samples in the middle half of the picture, and the number of all samples.
fn green_samples(image: &RgbaImage) -> [usize; 2] {
    let (width, height) = (image.width as usize, image.height as usize);
    let rows = (height / 4..height * 3 / 4).step_by(STEP);
    let places = rows.flat_map(|y| {
        let columns = (width / 4..width * 3 / 4).step_by(STEP);
        columns.map(move |x| (y * width + x) * 4)
    });
    let pixels: Vec<[i32; 3]> = places
        .map(|at| [0, 1, 2].map(|channel| i32::from(image.pixels[at + channel])))
        .collect();
    let is_green = |[r, g, b]: &&[i32; 3]| *g > r.max(b) + GREENER;
    [pixels.iter().filter(is_green).count(), pixels.len()]
}

#[cfg(test)]
mod tests {
    use super::green_samples;
    use crate::steps::drawing::frame_probe::RgbaImage;

    #[test]
    fn only_a_green_fill_counts() {
        let picture = |color: [u8; 4]| RgbaImage {
            width: 64,
            height: 64,
            pixels: color.repeat(64 * 64),
        };
        assert_eq!(green_samples(&picture([30, 31, 38, 255])), [0, 16]);
        assert_eq!(green_samples(&picture([40, 75, 50, 255])), [16, 16]);
    }
}
