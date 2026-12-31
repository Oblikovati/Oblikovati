// SPDX-License-Identifier: GPL-2.0-only
//! The colors at the camera target: a selected item has a different one (#4431).

use crate::steps::{
    drawing::frame_probe::{RgbaImage, capture_framebuffer, rgb_at},
    sketch::pick::ink::selection_color,
};
use crate::world::BddWorld;
use std::ops::RangeInclusive;

pub const KEY: &str = "color of the aimed item";

/// Two colors with a smaller difference in each channel look the same.
const SAME: i32 = 24;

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

/// The pointer gives its own color to an item, thus it goes away before the picture.
fn colors_without_pointer(world: &mut BddWorld) -> Vec<[i32; 3]> {
    let away = super::shared_live::viewport_offset(world, 200, 220);
    world.hover_at(away).expect("viewport hover");
    target_colors(&capture_framebuffer(world))
}

/// An earlier step clicked the item at the camera target.
///
/// # Example
/// `pick_colour::is_noted(world)`
pub fn is_noted(world: &BddWorld) -> bool {
    world.sketch.kv.contains_key(KEY)
}

/// The item at the camera target has a different color than before the click, also when the
/// pointer is not on it.
///
/// # Example
/// `pick_colour::is_highlighted(world)`
pub fn is_highlighted(world: &mut BddWorld) {
    let before = world.sketch.kv.get(KEY).cloned();
    let before = before.expect("color before the click: expected an aimed click");
    let now = colors_without_pointer(world);
    let before = parse(&before);
    assert!(
        new_color(&before, &now).is_some(),
        "colors of the picked item: expected a highlight, got {now:?} and {before:?} before"
    );
}

/// The point at the camera target has the color of the selection, and the curve that starts there
/// does not have it. Before the click the curve can have this color, thus a comparison with the
/// colors before the click tells nothing.
///
/// # Example
/// `pick_colour::only_point_is_highlighted(world)`
pub fn only_point_is_highlighted(world: &mut BddWorld) {
    let wanted = selection_color(world).map(i32::from);
    let away = super::shared_live::viewport_offset(world, 200, 220);
    world.hover_at(away).expect("viewport hover");
    let img = capture_framebuffer(world);
    let has = |range| has_color(&img, range, wanted);
    assert!(has(0..=REACH), "point: expected the color {wanted:?}");
    assert!(!has(CURVE), "curve: expected no color {wanted:?}");
}

/// Distances from the middle where only the curve is, in pixels.
const CURVE: RangeInclusive<i32> = 20..=60;

/// A pixel whose distance from the middle is in `range` has `color`.
fn has_color(img: &RgbaImage, range: RangeInclusive<i32>, color: [i32; 3]) -> bool {
    let [x, y] = [img.width, img.height].map(|size| (size / 2) as i32);
    let side = -*range.end()..=*range.end();
    let mut offsets = side
        .clone()
        .flat_map(|dy| side.clone().map(move |dx| (dx, dy)));
    offsets.any(|(dx, dy)| {
        let seen = rgb_at(img, x + dx, y + dy).map(|it| it.map(i32::from));
        range.contains(&dx.abs().max(dy.abs())) && seen.is_some_and(|it| !differ(it, color))
    })
}

/// The item at the camera target has only colors that it had before the click.
///
/// # Example
/// `pick_colour::is_plain(world)`
pub fn is_plain(world: &mut BddWorld) {
    let before = world.sketch.kv.get(KEY).cloned();
    let before = parse(&before.expect("color before the click: expected an aimed click"));
    let now = colors_without_pointer(world);
    let highlight = new_color(&before, &now);
    assert_eq!(highlight, None, "colors of the item: expected {before:?}");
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

#[cfg(test)]
#[path = "pick_colour_tests.rs"]
mod tests;
