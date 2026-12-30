// SPDX-License-Identifier: GPL-2.0-only
//! The grid lines behind the sketch in the picture of the window (#4430).

use super::view_colors::{self, Color};
use crate::{steps::drawing::frame_probe::pictures_at, wait::wait_for, world::BddWorld};
use std::time::Duration;

const PICTURE_TIME: Duration = Duration::from_secs(3);
/// Color probes on each side of the area, near one for each pixel.
const PROBES: usize = 400;
/// A grid line is brighter than the background by this value, as a sum of the channels.
const LINE: i32 = 12;
/// A row of the area crosses more lines than this in the fine grid, and fewer in the coarse one.
const DENSE: usize = 20;
/// The middle column of lines comes from this many rows, because geometry can cover one row.
const ROWS: usize = 9;

fn brightness(color: &Color) -> i32 {
    color.iter().map(|part| i32::from(*part)).sum()
}

/// The vertical lines that a row of probes crosses.
fn crossings(row: &[Color]) -> usize {
    let mut values: Vec<i32> = row.iter().map(brightness).collect();
    let lit: Vec<bool> = {
        let shown = values.clone();
        values.sort_unstable();
        let background = values[values.len() / 4];
        shown
            .iter()
            .map(|value| value - background >= LINE)
            .collect()
    };
    lit.windows(2).filter(|pair| !pair[0] && pair[1]).count()
}

/// The right part of the view. A panel with options covers the middle, and its border looks like a
/// line.
fn free_area(world: &BddWorld) -> [i16; 4] {
    let [_, top, _, height] = view_colors::middle(world);
    let [left, _, width, _] = world.window_bounds().expect("bounds of the window");
    [left + width * 11 / 20, top, width * 7 / 20, height]
}

fn lines(world: &mut BddWorld) -> usize {
    let area = free_area(world);
    let picture = pictures_at(world, &[area], PROBES).swap_remove(0);
    let rows = picture.chunks(PROBES).step_by(PROBES / ROWS);
    let mut counts: Vec<usize> = rows.map(crossings).collect();
    counts.sort_unstable();
    counts[counts.len() / 2]
}

fn settles(world: &mut BddWorld, wanted: &str, is_right: impl Fn(usize) -> bool) {
    let mut count = 0;
    let settled = wait_for(PICTURE_TIME, || {
        count = lines(world);
        is_right(count).then_some(())
    });
    assert!(
        settled.is_some(),
        "grid: expected {wanted}, got {count} lines across the view"
    );
}

/// The view shows the fine grid.
///
/// # Example
/// `grid_view::is_dense(world)`
pub(super) fn is_dense(world: &mut BddWorld) {
    settles(world, "many lines", |count| count >= DENSE);
}

/// The view shows only the coarse grid.
///
/// # Example
/// `grid_view::is_coarse(world)`
pub(super) fn is_coarse(world: &mut BddWorld) {
    settles(world, "some lines", |count| (2..DENSE).contains(&count));
}

/// The view shows no grid. An axis can still cross the area.
///
/// # Example
/// `grid_view::is_absent(world)`
pub(super) fn is_absent(world: &mut BddWorld) {
    settles(world, "no grid line", |count| count < 2);
}

#[cfg(test)]
mod tests {
    use super::{Color, crossings};

    #[test]
    fn a_row_counts_each_bright_line_one_time() {
        let mut row: Vec<Color> = vec![[20, 20, 30]; 40];
        assert_eq!(crossings(&row), 0);
        for start in [5, 15, 25] {
            row[start] = [90, 90, 90];
            row[start + 1] = [90, 90, 90];
        }
        assert_eq!(crossings(&row), 3);
    }
}
