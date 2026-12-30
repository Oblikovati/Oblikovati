// SPDX-License-Identifier: GPL-2.0-only
//! Pixel-level verification of rendered drawing frames (e.g., Basic tolerance rectangle) (#4301).

use crate::world::BddWorld;
pub(crate) use oblikovati_bdd_core::steps::drawing::frame_probe::{
    RgbaImage, assert_label_has_rectangular_frame, capture_place, contrasts, is_green,
    local_background, rgb_at,
};

/// The part of a view that must have a colour other than the paper.
const FILLED_PART: f64 = 0.2;
const PROBES: i32 = 12;

/// Capture the live framebuffer and assert that surfaces, not only lines, fill a rectangle of the
/// screen (left, top, width, height).
pub(crate) fn assert_filled(world: &mut BddWorld, name: &str, place: [i16; 4]) {
    let (img, rect) = capture_place(world, place);
    let part = filled_part(&img, rect);
    assert!(
        part >= FILLED_PART,
        "view {name:?}: expected surfaces on more than {FILLED_PART} of {rect:?}, got {part:.3}"
    );
}

const LINE_PROBES: i32 = 60;
/// Half the width of the search across a line, and the distance to the paper beside it.
const LINE_REACH: i32 = 2;
const PAPER_BESIDE: i32 = 7;

/// The part of a level line (left, top, width, height) that is green.
pub(crate) fn green_part(world: &mut BddWorld, place: [i16; 4]) -> f64 {
    let (img, [x, y, width, _]) = capture_place(world, place);
    let hits = (0..LINE_PROBES).filter(|k| {
        let along = x + width * k / LINE_PROBES;
        let mut line = (-LINE_REACH..=LINE_REACH).filter_map(|off| rgb_at(&img, along, y + off));
        line.any(is_green)
    });
    hits.count() as f64 / f64::from(LINE_PROBES)
}

/// A place of the screen has the green ink of a selected item.
pub(crate) fn has_selected_ink(world: &mut BddWorld, place: [i16; 4]) -> bool {
    let (img, [x, y, width, height]) = capture_place(world, place);
    let mut points = (y..=y + height).flat_map(|py| (x..=x + width).map(move |px| [px, py]));
    points.any(|[px, py]| rgb_at(&img, px, py).is_some_and(is_green))
}

/// The part of an upright line between two points of the screen that has ink.
pub(crate) fn upright_line_part(world: &mut BddWorld, [x, top]: [i16; 2], bottom: i16) -> f64 {
    let (img, rect) = capture_place(world, [x, top, 0, bottom - top]);
    inked_part(&img, rect)
}

/// The part of a level line between two points of the screen that has ink.
pub(crate) fn level_line_part(world: &mut BddWorld, [left, y]: [i16; 2], right: i16) -> f64 {
    let (img, rect) = capture_place(world, [left, y, right - left, 0]);
    inked_level_part(&img, rect)
}

pub(crate) fn inked_part(img: &RgbaImage, [x, y, _, h]: [i32; 4]) -> f64 {
    inked(img, h, |along, across| [x + across, y + along])
}

pub(crate) fn inked_level_part(img: &RgbaImage, [x, y, w, _]: [i32; 4]) -> f64 {
    inked(img, w, |along, across| [x + along, y + across])
}

/// `place` gives the pixel at a distance along the line and across it.
fn inked(img: &RgbaImage, length: i32, place: impl Fn(i32, i32) -> [i32; 2]) -> f64 {
    let color = |along, across| {
        let [x, y] = place(along, across);
        rgb_at(img, x, y)
    };
    let hits = (0..LINE_PROBES).filter(|k| {
        let along = length * k / LINE_PROBES;
        let paper = color(along, PAPER_BESIDE);
        let mut line = (-LINE_REACH..=LINE_REACH).filter_map(|across| color(along, across));
        paper.is_some_and(|paper| line.any(|ink| contrasts(ink, paper)))
    });
    hits.count() as f64 / f64::from(LINE_PROBES)
}

/// A line covers few points of a grid, thus the part of a view that has only lines is small.
pub(crate) fn filled_part(img: &RgbaImage, [x, y, w, h]: [i32; 4]) -> f64 {
    let paper = local_background(img, [x, y, w, h], 1.0);
    let at = |start: i32, size: i32, k: i32| start + size * (2 * k + 1) / (2 * PROBES);
    let grid = (0..PROBES).flat_map(|i| (0..PROBES).map(move |j| [i, j]));
    let hits = grid.filter(|[i, j]| {
        let colour = rgb_at(img, at(x, w, *i), at(y, h, *j));
        colour.is_some_and(|colour| contrasts(colour, paper))
    });
    hits.count() as f64 / f64::from(PROBES * PROBES)
}
