// SPDX-License-Identifier: GPL-2.0-only
//! The colors at the camera target: a selected item has a different one (#4431).

use crate::steps::drawing::frame_probe::{RgbaImage, capture_framebuffer};
use crate::world::BddWorld;

pub const KEY: &str = "color of the aimed item";

/// The line at the camera target is at most this far from the middle pixel.
pub const REACH: i32 = 4;

/// Keep the colors of the item at the camera target before the click.
///
/// # Example
/// `pick_colour::note(world)`
pub fn note(world: &mut BddWorld) {
    let colors = target_colors(&capture_framebuffer(world));
    world.sketch.kv.insert(KEY.into(), format!("{colors:?}"));
}

/// The different colors near the middle.
pub fn target_colors(img: &RgbaImage) -> Vec<[i32; 3]> {
    let [x, y] = [img.width, img.height].map(|size| (size / 2) as i32);
    let near = -REACH..=REACH;
    let places = near
        .clone()
        .flat_map(|dy| near.clone().map(move |dx| (x + dx, y + dy)));
    let colors = places.map(|(x, y)| {
        let at = ((y * img.width as i32 + x) * 4) as usize;
        [0, 1, 2].map(|channel| i32::from(img.pixels[at + channel]))
    });
    let colors: std::collections::BTreeSet<_> = colors.collect();
    colors.into_iter().collect()
}
