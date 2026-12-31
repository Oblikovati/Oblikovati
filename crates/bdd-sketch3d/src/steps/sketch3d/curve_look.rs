// SPDX-License-Identifier: GPL-2.0-only
//! How the view draws the curve at the camera target: its color, and a solid or a dashed line
//! (#4430).

use super::{
    click_target::nth_entity_click_target, constraint_ops::set_camera_view,
    shared_live::hover_viewport_offset,
};
use crate::{
    steps::{
        camera_view::Space,
        drawing::frame_probe::{RgbaImage, capture_framebuffer, colors_at, rgb_at},
        sketch::pick::ink::{is_near, selection_color},
    },
    wait::wait_for,
    world::BddWorld,
};
use oblikovati_bdd_core::steps::sketch3d::pick_colour::target_colors;
use std::time::Duration;

type Color = [u8; 3];
/// The colors of a usual curve and of a construction curve in the dark theme.
pub(super) const PURPLE: Color = [155, 140, 255];
pub(super) const CYAN: Color = [56, 194, 235];
/// The color of a copy that follows its model edge.
pub(super) const YELLOW: Color = [255, 255, 0];
/// The color that the scenarios want for a fixed item.
pub(super) const WHITE: Color = [255, 255, 255];

const LOOK_TIME: Duration = Duration::from_secs(3);
/// Distances from the middle in pixels. A mark of a click can cover the nearest ones.
const RINGS: std::ops::RangeInclusive<i32> = 10..=70;
/// The edge of a line is a mix with the background; a pixel with less of the color is not ink.
const LEAST_PART: f64 = 0.3;
/// The largest distance from the mixed color.
const SAME: f64 = 40.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stroke {
    Solid,
    Dashed,
    /// No part of the curve has the color.
    Absent,
}

/// The first entity of `kind` has `color` as a line of this `stroke`. The camera goes to it, and
/// the pointer goes away from it.
///
/// # Example
/// `curve_look::has(world, "line", curve_look::CYAN, curve_look::Stroke::Dashed)`
pub(super) fn has(world: &mut BddWorld, kind: &str, color: Color, stroke: Stroke) {
    let target = nth_entity_click_target(world, kind, 0);
    at_place(world, target, color, stroke);
}

/// As [`has`], for the curve that is at the camera target.
///
/// # Example
/// `curve_look::at_target(world, curve_look::PURPLE, curve_look::Stroke::Solid)`
pub(super) fn at_target(world: &mut BddWorld, color: Color, stroke: Stroke) {
    hover_viewport_offset(world, 200, 220);
    let mut inked = Vec::new();
    let settled = wait_for(LOOK_TIME, || {
        inked = rings_with(&capture_framebuffer(world), color);
        (stroke_of(&inked) == Some(stroke)).then_some(())
    });
    let count = inked.iter().filter(|has| **has).count();
    assert!(
        settled.is_some(),
        "curve at the camera target: expected {stroke:?} in {color:?}, got ink at {count} of {} distances",
        inked.len()
    );
}

/// As [`has`], for the curve through `place`, in centimeters.
///
/// # Example
/// `curve_look::at_place(world, [2.5, 0.0, 3.0], curve_look::PURPLE, curve_look::Stroke::Solid)`
pub(super) fn at_place(world: &mut BddWorld, place: Space, color: Color, stroke: Stroke) {
    let eye = [place[0], place[1], place[2] + 8.0];
    set_camera_view(world, eye, place, "curve-look");
    at_target(world, color, stroke);
}

/// The mark of the first point of the sketch has `color`. The camera goes to it.
///
/// # Example
/// `curve_look::point_has(world, curve_look::WHITE)`
pub(super) fn point_has(world: &mut BddWorld, color: Color) {
    let place = nth_entity_click_target(world, "point", 0);
    let eye = [place[0], place[1], place[2] + 8.0];
    set_camera_view(world, eye, place, "point-look");
    hover_viewport_offset(world, 200, 220);
    let mut seen = Vec::new();
    let settled = wait_for(LOOK_TIME, || {
        seen = target_colors(&capture_framebuffer(world));
        seen.iter().any(|it| is_same(*it, color)).then_some(())
    });
    assert!(settled.is_some(), "point: expected {color:?}, got {seen:?}");
}

/// The square with its middle at `at` and with half the size `reach`, in pixels, has `color`.
///
/// # Example
/// `curve_look::area_has(world, [640, 400], 3, curve_look::CYAN)`
pub(super) fn area_has(world: &mut BddWorld, [x, y]: [i16; 2], reach: i16, color: Color) {
    let area = [x - reach, y - reach, 2 * reach + 1, 2 * reach + 1];
    let mut seen = Vec::new();
    let settled = wait_for(LOOK_TIME, || {
        seen = colors_at(world, area);
        seen.iter().any(|it| is_near(*it, color)).then_some(())
    });
    assert!(
        settled.is_some(),
        "area {area:?}: expected the color {color:?}, got {seen:?}"
    );
}

fn is_same(seen: [i32; 3], color: Color) -> bool {
    (0..3).all(|at| (seen[at] - i32::from(color[at])).abs() <= 24)
}

/// As [`has`], in the color of the selection.
///
/// # Example
/// `curve_look::has_selection_color(world, "line", curve_look::Stroke::Solid)`
pub(super) fn has_selection_color(world: &mut BddWorld, kind: &str, stroke: Stroke) {
    let color = selection_color(world);
    has(world, kind, color, stroke);
}

/// As [`at_target`], in the color of the selection.
///
/// # Example
/// `curve_look::target_has_selection_color(world, curve_look::Stroke::Dashed)`
pub(super) fn target_has_selection_color(world: &mut BddWorld, stroke: Stroke) {
    let color = selection_color(world);
    at_target(world, color, stroke);
}

/// A usual dash pattern has ink on about half of its length.
fn stroke_of(inked: &[bool]) -> Option<Stroke> {
    let count = inked.iter().filter(|has| **has).count() * 100;
    match count / inked.len().max(1) {
        95.. => Some(Stroke::Solid),
        25..=85 => Some(Stroke::Dashed),
        0..=3 => Some(Stroke::Absent),
        _ => None,
    }
}

/// Whether the curve has ink at each distance from the middle. Only one side counts, because the
/// strokes of one side can be opposite to the gaps of the other one.
fn rings_with(img: &RgbaImage, color: Color) -> Vec<bool> {
    let middle = [img.width, img.height].map(|size| (size / 2) as i32);
    let background = darkest(img, middle);
    let reach = *RINGS.end();
    let mut inked = vec![false; RINGS.count()];
    // A vertical line can be one or two pixels beside the middle, on the side that does not count.
    for dx in -2..=reach {
        for dy in (if dx <= 0 { 0 } else { -reach })..=reach {
            let distance = f64::from(dx).hypot(f64::from(dy)).round() as i32;
            let seen = rgb_at(img, middle[0] + dx, middle[1] + dy);
            if RINGS.contains(&distance) && seen.is_some_and(|it| is_ink(it, color, background)) {
                inked[(distance - RINGS.start()) as usize] = true;
            }
        }
    }
    inked
}

fn darkest(img: &RgbaImage, [x, y]: [i32; 2]) -> Color {
    let offsets = RINGS.flat_map(|dx| RINGS.map(move |dy| [dx, dy]));
    let colors = offsets.filter_map(|[dx, dy]| rgb_at(img, x + dx, y + dy));
    let sum = |color: &Color| color.iter().map(|part| u32::from(*part)).sum::<u32>();
    colors.min_by_key(sum).unwrap_or_default()
}

/// `seen` is `color`, or a mix of it with the background.
fn is_ink(seen: Color, color: Color, background: Color) -> bool {
    let above = |it: Color| [0, 1, 2].map(|at| f64::from(it[at]) - f64::from(background[at]));
    let (seen, full) = (above(seen), above(color));
    let dot = |a: [f64; 3], b: [f64; 3]| (0..3).map(|at| a[at] * b[at]).sum::<f64>();
    let part = (dot(seen, full) / dot(full, full)).min(1.0);
    let rest = [0, 1, 2].map(|at| seen[at] - full[at] * part);
    part >= LEAST_PART && dot(rest, rest).sqrt() <= SAME
}

#[cfg(test)]
mod tests {
    use super::*;

    const DARK: Color = [20, 22, 27];

    /// A horizontal line through the middle; a column has ink when `has_ink` accepts its distance.
    fn picture(color: Color, has_ink: impl Fn(i32) -> bool) -> RgbaImage {
        let size = 200;
        let mut pixels = Vec::new();
        for y in 0..size {
            for x in 0..size {
                let is_line = y == size / 2 && has_ink(x - size / 2);
                pixels.extend(if is_line { color } else { DARK });
                pixels.push(255);
            }
        }
        let side = size as u32;
        RgbaImage {
            width: side,
            height: side,
            pixels,
        }
    }

    #[test]
    fn a_line_with_gaps_is_dashed_also_when_the_other_side_fills_them() {
        let seen = |color, has_ink: fn(i32) -> bool| {
            stroke_of(&rings_with(&picture(color, has_ink), CYAN))
        };
        assert_eq!(seen(CYAN, |_| true), Some(Stroke::Solid));
        let dashes = |x: i32| (x.abs() % 12 < 6) == (x > 0);
        assert_eq!(seen(CYAN, dashes), Some(Stroke::Dashed));
        assert_eq!(seen(PURPLE, |_| true), Some(Stroke::Absent));
    }

    #[test]
    fn the_soft_edge_of_a_line_has_its_color() {
        let half = [0, 1, 2].map(|at| (CYAN[at] / 2) + (DARK[at] / 2));
        assert!(is_ink(half, CYAN, DARK));
        assert!(!is_ink(half, PURPLE, DARK) && !is_ink(DARK, CYAN, DARK));
    }
}
