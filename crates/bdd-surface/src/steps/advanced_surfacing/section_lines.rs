// SPDX-License-Identifier: GPL-2.0-only
//! Reads where the view draws the lines of cross sections, when the camera looks down (#4405).

use super::{audit::drawn_panels::pixel_of, geometry_probe::Point3};
use crate::{
    steps::{drawing::frame_probe::pictures_at, shell::live_controls::eventually},
    world::BddWorld,
};

/// Largest distance in pixels between the middle of a line and its place.
const SAME_PX: i16 = 2;

/// Only the lines of a section have this green. The model and the grid are gray.
fn is_section([red, green, blue]: [u8; 3]) -> bool {
    green > 150 && green - 60 > red && green - 60 > blue
}

/// The middle of each run of `true`.
fn middles(marks: &[bool]) -> Vec<i16> {
    let mut found = Vec::new();
    let mut start = None;
    for (at, is_mark) in marks.iter().chain([&false]).enumerate() {
        match (start, is_mark) {
            (None, true) => start = Some(at),
            (Some(from), false) => {
                found.push(((from + at - 1) / 2) as i16);
                start = None;
            }
            _ => {}
        }
    }
    found
}

/// The pixels of the section lines on the way from `from` to `to`. The way is a row or a column
/// of the screen, and the result is the distance in pixels from its start.
fn lines_between(world: &mut BddWorld, [from, to]: [[i16; 2]; 2]) -> Vec<i16> {
    let size = [0, 1].map(|axis: usize| (to[axis] - from[axis]).abs());
    let is_row = size[0] > size[1];
    let side = size[0].max(size[1]);
    let low = [0, 1].map(|axis: usize| from[axis].min(to[axis]));
    let area = match is_row {
        true => [low[0], low[1], side, 1],
        false => [low[0], low[1], 1, side],
    };
    let side = side as usize;
    let picture = pictures_at(world, &[area], side).remove(0);
    let step = if is_row { 1 } else { side };
    let marks = picture.into_iter().step_by(step).take(side);
    middles(&marks.map(is_section).collect::<Vec<_>>())
}

/// The view draws section lines at `places` on the way between the `ends`, and nowhere else there.
/// The way is along X or along Y, and the camera looks down at it.
///
/// # Example
/// `assert_lines(world, [[-5.0, 0.5, 0.0], [5.0, 0.5, 0.0]], &[[0.0, 0.5, 0.0]]);`
pub(crate) fn assert_lines(world: &mut BddWorld, ends: [Point3; 2], places: &[Point3]) {
    world.settle_input();
    eventually("the lines of the cross sections", || {
        let ends = ends.map(|at| pixel_of(world, at));
        let axis = usize::from((ends[1][0] - ends[0][0]).abs() < (ends[1][1] - ends[0][1]).abs());
        let start = ends[0][axis].min(ends[1][axis]);
        let wanted = places.iter().map(|at| pixel_of(world, *at)[axis] - start);
        let mut wanted: Vec<i16> = wanted.collect();
        wanted.sort_unstable();
        wanted.dedup_by(|a, b| a.abs_diff(*b) <= SAME_PX.unsigned_abs());
        let drawn = lines_between(world, ends);
        let is_same = drawn.len() == wanted.len()
            && drawn
                .iter()
                .zip(&wanted)
                .all(|(a, b)| (a - b).abs() <= SAME_PX);
        let message = || format!("expected lines at the pixels {wanted:?}, got {drawn:?}");
        is_same.then_some(()).ok_or_else(message)
    });
}

/// The `area` of the screen has a part of a section line.
///
/// # Example
/// `let is_drawn = has_line(world, [300, 200, 5, 5]);`
pub(crate) fn has_line(world: &mut BddWorld, area: [i16; 4]) -> bool {
    let side = area[2].max(area[3]) as usize;
    let picture = pictures_at(world, &[area], side).remove(0);
    picture.into_iter().any(is_section)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_run_has_one_middle() {
        let marks = [false, true, true, true, false, false, true];
        assert_eq!(middles(&marks), [2, 6]);
        assert!(middles(&[false; 3]).is_empty());
    }

    #[test]
    fn only_the_green_of_a_section_is_a_line() {
        assert!(is_section([51, 242, 115]));
        assert!(!is_section([180; 3]) && !is_section([94, 234, 212]) && !is_section([20; 3]));
    }
}
