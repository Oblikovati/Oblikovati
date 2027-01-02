// SPDX-License-Identifier: GPL-2.0-only
//! The bitmap of an inserted image in the picture of the window (#4430). The contract does not tell
//! the content of the bitmap.

use super::view_colors::{self, Color};
use crate::{steps::drawing::frame_probe::pictures_at, wait::wait_for, world::BddWorld};
use std::{collections::BTreeSet, time::Duration};

const PICTURE_TIME: Duration = Duration::from_secs(3);
/// Color probes on each side of the area of the sketch.
const PROBES: usize = 160;
/// The channels of a color of the bitmaps differ more than this. The background, the grid, and the
/// usual curves are nearer to gray.
const STRONG: u8 = 150;
/// The marked origin has fewer strong places than a bitmap, and the lines of the axes have none.
const BITMAP_PLACES: usize = 12;
/// Each channel of a shaded face is brighter than this, and the background is darker.
const SHADE: u8 = 60;
/// A body covers a larger part of the view than the lines of the sketch.
const BODY_PART: f64 = 0.1;
/// The probes of a corner are this part of the bitmap away from its border.
const INSET: f64 = 0.12;
/// The state of the scenario has the last seen bitmap under this name.
const SEEN: &str = "seen_bitmap";

/// The colors in the pictures of the fixtures.
pub(super) const RED: Color = [240, 30, 30];
pub(super) const GREEN: Color = [30, 210, 70];
pub(super) const BLUE: Color = [30, 80, 240];
pub(super) const WHITE: Color = [235, 235, 235];
pub(super) const ORANGE: Color = [240, 180, 40];
/// Only the changed picture has it, in the places of the orange.
pub(super) const CYAN: Color = [20, 220, 220];

/// An area of the screen: left, top, width, and height.
pub(super) type Area = [i16; 4];

/// The probes of an area, one row after the other.
fn probes(world: &mut BddWorld, area: Area) -> Vec<Color> {
    pictures_at(world, &[area], PROBES).swap_remove(0)
}

fn is_strong(color: &Color) -> bool {
    let most = color.iter().max().expect("three channels");
    let least = color.iter().min().expect("three channels");
    most - least > STRONG
}

/// The rows and the columns of the probes in a strong area. A line is not wide enough for one.
fn strong_places(colors: &[Color]) -> Vec<[usize; 2]> {
    places_in_area(colors, is_strong)
}

/// The rows and the columns of the probes that have the color together with the next probes to the
/// right and down. A line is not wide enough for this.
fn places_in_area(colors: &[Color], has_color: fn(&Color) -> bool) -> Vec<[usize; 2]> {
    let is_area = |row: usize, column: usize| {
        let around = [[0, 0], [0, 1], [1, 0], [1, 1]];
        let mut around = around.into_iter();
        around.all(|[down, right]| has_color(&colors[(row + down) * PROBES + column + right]))
    };
    let last = PROBES - 1;
    let places = (0..last).flat_map(|row| (0..last).map(move |column| [row, column]));
    places
        .filter(|[row, column]| is_area(*row, *column))
        .collect()
}

fn is_shade(color: &Color) -> bool {
    color.iter().all(|part| *part > SHADE)
}

/// The part of the picture that a shaded area covers. The grid lines are bright too, but they are
/// no area.
fn shaded_part(colors: &[Color]) -> f64 {
    places_in_area(colors, is_shade).len() as f64 / colors.len() as f64
}

fn has_bitmap(colors: &[Color]) -> bool {
    strong_places(colors).len() >= BITMAP_PLACES
}

/// The middle of the view shows a bitmap, or it shows none.
///
/// # Example
/// `image_view::is_shown(world, true)`
pub(super) fn is_shown(world: &mut BddWorld, shown: bool) {
    let area = view_colors::middle(world);
    is_shown_in(world, area, shown);
}

/// The area shows a bitmap, or it shows none.
///
/// # Example
/// `image_view::is_shown_in(world, [900, 600, 90, 90], true)`
pub(super) fn is_shown_in(world: &mut BddWorld, area: Area, shown: bool) {
    let settled = wait_for(PICTURE_TIME, || {
        (has_bitmap(&probes(world, area)) == shown).then_some(())
    });
    assert!(settled.is_some(), "view: expected a bitmap = {shown}");
}

/// The middle of the view shows this number of bitmaps that do not touch.
///
/// # Example
/// `image_view::are_shown(world, 2)`
pub(super) fn are_shown(world: &mut BddWorld, count: usize) {
    let area = view_colors::middle(world);
    let mut found = 0;
    let settled = wait_for(PICTURE_TIME, || {
        found = bitmap_count(&probes(world, area));
        (found == count).then_some(())
    });
    assert!(
        settled.is_some(),
        "view: expected {count} bitmaps, got {found}"
    );
}

fn bitmap_count(colors: &[Color]) -> usize {
    let mut left: BTreeSet<[usize; 2]> = strong_places(colors).into_iter().collect();
    let mut count = 0;
    while let Some(first) = left.pop_first() {
        let size = take_neighbors(&mut left, first);
        count += usize::from(size >= BITMAP_PLACES);
    }
    count
}

/// Remove all places that touch `first` directly or through others, and count them.
fn take_neighbors(left: &mut BTreeSet<[usize; 2]>, first: [usize; 2]) -> usize {
    let mut open = vec![first];
    let mut size = 0;
    while let Some([row, column]) = open.pop() {
        size += 1;
        let near = |place: &[usize; 2]| place[0].abs_diff(row) < 3 && place[1].abs_diff(column) < 3;
        open.extend(left.extract_if(.., |place| near(place)));
    }
    size
}

/// Keep the picture of the area for `is_changed`.
///
/// # Example
/// `image_view::note(world, [900, 600, 90, 90])`
pub(super) fn note(world: &mut BddWorld, area: Area) {
    let colors = probes(world, area);
    let text = serde_json::to_string(&colors).expect("colors as JSON");
    world.sketch.kv.insert(SEEN.into(), text);
}

/// The picture of the area is different from the noted one, or it is the same.
///
/// # Example
/// `image_view::is_changed(world, [900, 600, 90, 90], true)`
pub(super) fn is_changed(world: &mut BddWorld, area: Area, changed: bool) {
    let noted = world.sketch.kv.get(SEEN);
    let noted = noted.expect("image: expected an earlier step that sees the bitmap");
    let noted: Vec<Color> = serde_json::from_str(noted).expect("colors as JSON");
    let settled = wait_for(PICTURE_TIME, || {
        ((probes(world, area) != noted) == changed).then_some(())
    });
    assert!(
        settled.is_some(),
        "bitmap: expected a change of the picture = {changed}"
    );
}

/// The view shows the shading of a body behind the sketch, or it shows none.
///
/// # Example
/// `image_view::body_is_shaded(world, false)`
pub(super) fn body_is_shaded(world: &mut BddWorld, shaded: bool) {
    let area = view_colors::middle(world);
    let mut part = 0.0;
    let settled = wait_for(PICTURE_TIME, || {
        part = shaded_part(&probes(world, area));
        ((part > BODY_PART) == shaded).then_some(())
    });
    assert!(
        settled.is_some(),
        "view: expected a shaded body = {shaded}, but {part:.2} of the view is bright"
    );
}

/// The first and the last row, and the first and the last column of the bitmap.
fn borders(colors: &[Color]) -> Option<[[usize; 2]; 2]> {
    let places = strong_places(colors);
    let range = |axis: usize| {
        let along = places.iter().map(|place| place[axis]);
        // A strong place has also the next probe.
        Some([along.clone().min()?, along.max()? + 1])
    };
    Some([range(0)?, range(1)?])
}

fn corners(colors: &[Color]) -> Option<[Color; 4]> {
    let [rows, columns] = borders(colors)?;
    let place = |[low, high]: [usize; 2], part: f64| low + ((high - low) as f64 * part) as usize;
    let at = |down: f64, right: f64| colors[place(rows, down) * PROBES + place(columns, right)];
    let far = 1.0 - INSET;
    Some([
        at(INSET, INSET),
        at(INSET, far),
        at(far, INSET),
        at(far, far),
    ])
}

/// The corners of the bitmap have these colors: the two upper ones, then the two lower ones.
///
/// # Example
/// `image_view::corners_are(world, [900, 600, 90, 90], [GREEN, WHITE, RED, BLUE])`
pub(super) fn corners_are(world: &mut BddWorld, area: Area, wanted: [Color; 4]) {
    let mut found = None;
    let settled = wait_for(PICTURE_TIME, || {
        found = corners(&probes(world, area));
        let mut pairs = found?.into_iter().zip(wanted);
        pairs
            .all(|(found, wanted)| view_colors::is_near(found, wanted))
            .then_some(())
    });
    assert!(
        settled.is_some(),
        "corners of the bitmap: expected {wanted:?}, got {found:?}"
    );
}

#[cfg(test)]
mod tests {
    use super::{BODY_PART, Color, PROBES, bitmap_count, corners, has_bitmap, shaded_part};

    #[test]
    fn the_corners_of_a_bitmap_have_their_own_colors() {
        let dark: Color = [20, 20, 20];
        let mut colors = vec![dark; PROBES * PROBES];
        assert!(!has_bitmap(&colors));
        for row in 10..50 {
            for column in 20..60 {
                let red = if row < 30 { 255 } else { 0 };
                let blue = if column < 40 { 255 } else { 0 };
                colors[row * PROBES + column] = [red, 255 - red, blue];
            }
        }
        assert!(has_bitmap(&colors));
        assert_eq!(bitmap_count(&colors), 1);
        let wanted = [[255, 0, 255], [255, 0, 0], [0, 255, 255], [0, 255, 0]];
        assert_eq!(corners(&colors), Some(wanted));
    }

    /// Sketch-visibility: the bright lines of the grid covered more of the probes than the limit.
    #[test]
    fn grid_lines_are_no_body_and_an_area_is_one() {
        let (dark, bright): (Color, Color) = ([28, 31, 39], [71, 79, 90]);
        let grid = (0..PROBES * PROBES).map(|index| {
            let on_line = index / PROBES % 5 == 0 || index % PROBES % 5 == 0;
            if on_line { bright } else { dark }
        });
        let mut colors: Vec<Color> = grid.collect();
        assert!(shaded_part(&colors) < BODY_PART);
        for row in 0..PROBES / 2 {
            colors[row * PROBES..][..PROBES / 2].fill(bright);
        }
        assert!(shaded_part(&colors) > BODY_PART);
    }
}
