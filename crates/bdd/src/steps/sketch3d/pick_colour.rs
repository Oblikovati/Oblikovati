// SPDX-License-Identifier: GPL-2.0-only
//! The colors at the camera target: a selected item has a different one (#4431).

use crate::{
    steps::drawing::frame_probe::{RgbaImage, capture_framebuffer},
    world::BddWorld,
};

const KEY: &str = "color of the aimed item";
/// The line at the camera target is at most this far from the middle pixel.
const REACH: i32 = 4;
/// Two colors with a smaller difference in each channel look the same.
const SAME: i32 = 24;

/// Keep the colors of the item at the camera target before the click.
///
/// # Example
/// `pick_colour::note(world)`
pub(super) fn note(world: &mut BddWorld) {
    let colors = target_colors(&capture_framebuffer(world));
    world.sketch.kv.insert(KEY.into(), format!("{colors:?}"));
}

/// An earlier step clicked the item at the camera target.
///
/// # Example
/// `pick_colour::is_noted(world)`
pub(super) fn is_noted(world: &BddWorld) -> bool {
    world.sketch.kv.contains_key(KEY)
}

/// The item at the camera target has a different color than before the click, also when the
/// pointer is not on it.
///
/// # Example
/// `pick_colour::is_highlighted(world)`
pub(super) fn is_highlighted(world: &mut BddWorld) {
    let before = world.sketch.kv.get(KEY).cloned();
    let before = before.expect("color before the click: expected an aimed click");
    super::shared_live::hover_viewport_offset(world, 200, 220);
    let now = target_colors(&capture_framebuffer(world));
    let before = parse(&before);
    assert!(
        new_color(&before, &now).is_some(),
        "colors of the picked item: expected a highlight, got {now:?} and {before:?} before"
    );
}

fn parse(text: &str) -> Vec<[i32; 3]> {
    let numbers = text.split(|sign: char| !sign.is_ascii_digit());
    let channels: Vec<i32> = numbers.filter_map(|part| part.parse().ok()).collect();
    channels.as_chunks::<3>().0.to_vec()
}

/// A color that is far from each color before. The highlight does not cover each pixel of the
/// item, thus one pixel is not sufficient for the comparison.
fn new_color(before: &[[i32; 3]], now: &[[i32; 3]]) -> Option<[i32; 3]> {
    let is_new = |color: &&[i32; 3]| before.iter().all(|old| differ(*old, **color));
    now.iter().find(is_new).copied()
}

fn differ(a: [i32; 3], b: [i32; 3]) -> bool {
    (0..3).any(|channel| (a[channel] - b[channel]).abs() > SAME)
}

/// The different colors near the middle.
fn target_colors(img: &RgbaImage) -> Vec<[i32; 3]> {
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

#[cfg(test)]
#[path = "pick_colour_tests.rs"]
mod tests;
