// SPDX-License-Identifier: GPL-2.0-only
//! The colors at the camera target: a selected item has a different one (#4431).

use crate::{steps::drawing::frame_probe::capture_framebuffer, world::BddWorld};
pub(crate) use oblikovati_bdd_core::steps::sketch3d::pick_colour::{KEY, note, target_colors};

/// Two colors with a smaller difference in each channel look the same.
const SAME: i32 = 24;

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

/// The item at the camera target has only colors that it had before the click.
///
/// # Example
/// `pick_colour::is_plain(world)`
pub(super) fn is_plain(world: &mut BddWorld) {
    let before = world.sketch.kv.get(KEY).cloned();
    let before = parse(&before.expect("color before the click: expected an aimed click"));
    super::shared_live::hover_viewport_offset(world, 200, 220);
    let now = target_colors(&capture_framebuffer(world));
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
