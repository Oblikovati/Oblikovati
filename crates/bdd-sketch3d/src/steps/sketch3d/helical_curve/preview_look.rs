// SPDX-License-Identifier: GPL-2.0-only
//! The dashed helix that the open Helical Curve command draws around the clicked axis (#4430).

use crate::{
    steps::{
        drawing::frame_probe::{capture_place, rgb_at},
        sketch::pick::ink::is_near,
        sketch3d::{
            curve_on_face_look::preview_color,
            shared_live::{hover_viewport_offset, viewport_offset},
        },
    },
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

/// The steps click an axis that goes straight up through the middle of the view. The area around
/// it, in pixels from the middle: left, top, right, and bottom.
const AROUND_AXIS: [i16; 4] = [-150, -220, 150, 90];
/// The least number of pixels with ink on each side of the axis; a mark has fewer.
const LEAST_INK: usize = 30;
const LOOK_TIME: Duration = Duration::from_secs(3);
const NOTED: &str = "pixels of the helix preview";

/// The pixels of the preview, from the middle of the view.
type Ink = Vec<[i16; 2]>;

/// The helix is on the two sides of its axis, with gaps between its dashes.
///
/// # Example
/// `preview_look::is_shown(world)`
pub(super) fn is_shown(world: &mut BddWorld) {
    let ink = settled_ink(world, |ink| least_side(ink) >= LEAST_INK);
    let side = least_side(&ink);
    assert!(
        side >= LEAST_INK,
        "helix preview: expected {LEAST_INK} pixels on each side of the axis, got {side}"
    );
    let pieces = piece_count(&ink);
    assert!(
        pieces >= 4,
        "helix preview: expected dashes, got {pieces} pieces"
    );
    world.sketch.kv.insert(NOTED.into(), format!("{ink:?}"));
}

/// The helix is there, and its picture is different from the one that an earlier step saw.
///
/// # Example
/// `preview_look::is_changed(world)`
pub(super) fn is_changed(world: &mut BddWorld) {
    let before = world.sketch.kv.get(NOTED).cloned();
    let before = before.expect("helix preview: expected a step that saw it before");
    let is_new = |ink: &Ink| format!("{ink:?}") != before;
    let ink = settled_ink(world, |ink| is_new(ink) && least_side(ink) >= LEAST_INK);
    assert!(
        is_new(&ink),
        "helix preview: the start point changed nothing"
    );
    is_shown(world);
}

/// No pixel has the color of the preview.
///
/// # Example
/// `preview_look::is_gone(world)`
pub(super) fn is_gone(world: &mut BddWorld) {
    let ink = settled_ink(world, Vec::is_empty);
    assert!(ink.is_empty(), "helix preview: expected none, got {ink:?}");
}

fn settled_ink(world: &mut BddWorld, is_done: impl Fn(&Ink) -> bool) -> Ink {
    let color = preview_color(world);
    // The item below the pointer has a different color.
    hover_viewport_offset(world, 200, 220);
    let mut ink = Ink::new();
    wait_for(LOOK_TIME, || {
        ink = ink_around_axis(world, color);
        is_done(&ink).then_some(())
    });
    ink
}

/// The window does not start at the corner of the screen, thus the picture has its own positions.
fn ink_around_axis(world: &mut BddWorld, color: [u8; 3]) -> Ink {
    let [left, top, right, bottom] = AROUND_AXIS;
    let [x, y] = viewport_offset(world, left, top);
    let (img, [x, y, ..]) = capture_place(world, [x, y, right - left, bottom - top]);
    let places = (top..=bottom).flat_map(|down| (left..=right).map(move |across| [across, down]));
    let has_ink = |[across, down]: &[i16; 2]| {
        let [from_left, from_top] = [across - left, down - top].map(i32::from);
        let seen = rgb_at(&img, x + from_left, y + from_top);
        seen.is_some_and(|it| is_near(it, color))
    };
    places.filter(has_ink).collect()
}

fn least_side(ink: &Ink) -> usize {
    let left = ink.iter().filter(|at| at[0] < 0).count();
    let right = ink.iter().filter(|at| at[0] > 0).count();
    left.min(right)
}

/// The number of groups of pixels that do not touch.
fn piece_count(ink: &Ink) -> usize {
    let mut rest: std::collections::BTreeSet<[i16; 2]> = ink.iter().copied().collect();
    let mut count = 0;
    while let Some(first) = rest.pop_first() {
        count += 1;
        let mut open = vec![first];
        while let Some([x, y]) = open.pop() {
            let near = (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| [x + dx, y + dy]));
            open.extend(near.filter(|at| rest.remove(at)));
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dashes_are_pieces_and_each_side_counts_alone() {
        let ink = vec![[-3, 0], [-2, 0], [-2, 1], [4, 0], [9, 9]];
        assert_eq!((piece_count(&ink), least_side(&ink)), (3, 2));
    }
}
