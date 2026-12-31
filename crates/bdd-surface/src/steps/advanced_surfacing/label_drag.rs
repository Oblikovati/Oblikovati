// SPDX-License-Identifier: GPL-2.0-only
//! The drag of the label of a locator, and the place of the label after it (#4405).

use super::{
    audit::{
        drawn_panels::pixel_of,
        notes::{recall, remember},
    },
    geometry_probe::Point3,
    locator_text::label_middle,
    shared::start_named_tool,
};
use crate::{
    steps::{drawing::frame_probe::pictures_at, shell::live_controls::eventually},
    world::BddWorld,
};

const NOTE: &str = "dragged-label";
/// The drag in pixels.
const DRAG: [i16; 2] = [40, -100];
/// Largest difference in pixels between two positions of a label.
const SAME_PIXEL: f64 = 3.0;
/// Half of the side in pixels of the area where a leader must be.
const LEADER_AREA: i16 = 6;

/// Drag the label with `words` with Move Locator, and keep its new position from the measured
/// place `at`.
///
/// # Example
/// `drag_label(world, "50 mm", [2.5, 0.0, 0.0]);`
pub(crate) fn drag_label(world: &mut BddWorld, words: &str, at: Point3) {
    start_named_tool(world, "Move Locator");
    let start = label_middle(world, words, at);
    let from = start.map(|value| value.round() as i16);
    let to = [from[0] + DRAG[0], from[1] + DRAG[1]];
    let dragged = world.drag_between(from, to, 8);
    dragged.unwrap_or_else(|e| panic!("drag {words:?} from {from:?} to {to:?}: {e}"));
    let place = pixel_of(world, at).map(f64::from);
    let end = [0, 1].map(|axis| start[axis] + f64::from(DRAG[axis]) - place[axis]);
    remember(world, NOTE, &end);
    assert_label_dragged(world, words, at);
}

/// The label with `words` is where `drag_label` put it from the measured place `at`. The view must
/// have the same scale.
///
/// # Example
/// `assert_label_dragged(world, "50 mm", [2.5, 0.0, 0.0]);`
pub(crate) fn assert_label_dragged(world: &BddWorld, words: &str, at: Point3) {
    let wanted = recall(world, NOTE);
    let place = pixel_of(world, at).map(f64::from);
    eventually("the dragged label", || {
        let middle = label_middle(world, words, at);
        let from_place = [0, 1].map(|axis| middle[axis] - place[axis]);
        let far = (from_place[0] - wanted[0]).hypot(from_place[1] - wanted[1]);
        let message = || format!("{words:?}: expected it {wanted:?} away, got {from_place:?}");
        (far <= SAME_PIXEL).then_some(()).ok_or_else(message)
    });
}

/// A line of the color of the locators leaves the place `at` in the direction `to`, in pixels.
///
/// # Example
/// `assert_leader(world, [2.0, 5.0, 0.0], [16, -16]);`
pub(crate) fn assert_leader(world: &mut BddWorld, at: Point3, to: [i16; 2]) {
    let place = pixel_of(world, at);
    let corner = [0, 1].map(|axis| place[axis] + to[axis] - LEADER_AREA);
    let area = [corner[0], corner[1], 2 * LEADER_AREA, 2 * LEADER_AREA];
    let colors = pictures_at(world, &[area], 24).remove(0);
    let is_leader = |[red, green, blue]: &[u8; 3]| *red > 200 && *green > 170 && *blue < 150;
    assert!(
        colors.iter().any(is_leader),
        "expected a leader in {area:?}, got none"
    );
}
