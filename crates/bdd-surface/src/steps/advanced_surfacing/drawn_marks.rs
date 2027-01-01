// SPDX-License-Identifier: GPL-2.0-only
//! Marks that a display tool adds to the view or takes away: lines, corners and grids (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::{
                drawn_panels::{area_at, look_down_at, pixel_of},
                notes::{recall, remember},
            },
            geometry_probe::Point3,
        },
        drawing::frame_probe::pictures_at,
        shell::live_controls::eventually,
    },
    world::BddWorld,
};

/// Samples along each side of the area around the place of an edge.
const EDGE_SAMPLES: u8 = 8;
/// Smallest difference in one colour channel that a user can see.
const VISIBLE: u8 = 12;
/// Half of the length in pixels of the row of pixels that goes across a line.
const REACH: i16 = 15;
/// Columns in pixels beside a place, because the place can be in a gap of a dashed line.
const DASH_STEPS: [i16; 3] = [0, 5, 10];
/// Half of the length in pixels of the row where a body can be.
const HALF_ROW: i16 = 300;
/// Width in pixels of the browser at the left side of the view.
const BROWSER_PX: i16 = 365;
/// Height in pixels of the ribbon above the view.
const RIBBON_PX: i16 = 155;
/// Height in pixels of the document tabs and the status bar below the view.
const BELOW_PX: i16 = 55;

fn differs(a: [u8; 3], b: [u8; 3]) -> bool {
    a.iter().zip(b).any(|(a, b)| a.abs_diff(b) >= VISIBLE)
}

/// Largest run of pixels in `column` that are different from its first pixel.
fn run_of_marks(column: &[[u8; 3]]) -> usize {
    let is_background = |colour: &[u8; 3]| !differs(*colour, column[0]);
    let runs = column.split(is_background).map(<[_]>::len);
    runs.max().unwrap_or_default()
}

/// Width in pixels of the line along X that goes through `at`, or 0 without a line. The camera looks
/// down at the place.
///
/// # Example
/// `let width = line_width(world, [5.0, 0.0, 0.0]);`
pub(crate) fn line_width(world: &mut BddWorld, at: Point3) -> usize {
    look_down_at(world, at);
    world.settle_input();
    let [x, y] = pixel_of(world, at);
    let side = 2 * REACH;
    let columns = DASH_STEPS.map(|step| [x + step, y - REACH, 1, side]);
    let pictures = pictures_at(world, &columns, side as usize).into_iter();
    let widths = pictures.map(|picture| {
        let column: Vec<_> = picture.into_iter().step_by(side as usize).collect();
        run_of_marks(&column)
    });
    widths.max().unwrap_or_default()
}

/// The part of a line along X through `at` that has ink, from 0 to 1. A dotted line has less than
/// a solid one. The camera looks down at the place.
///
/// # Example
/// `let is_solid = line_ink(world, [5.0, 0.8, 0.0]) > 0.95;`
pub(crate) fn line_ink(world: &mut BddWorld, at: Point3) -> f64 {
    look_down_at(world, at);
    world.settle_input();
    let [x, y] = pixel_of(world, at);
    let side = 2 * REACH;
    let blocks = [-4, -3, -2, -1, 0, 1, 2, 3].map(|step| [x + step * side, y - REACH, side, side]);
    let pictures = pictures_at(world, &blocks, side as usize);
    let columns = pictures.iter().flat_map(|picture| {
        let column = |start: usize| picture.iter().skip(start).step_by(side as usize);
        (0..side as usize).map(move |start| column(start).copied().collect::<Vec<_>>())
    });
    let inked: Vec<bool> = columns.map(|column| has_dark_mark(&column)).collect();
    inked.iter().filter(|has_ink| **has_ink).count() as f64 / inked.len() as f64
}

/// The column has a pixel near its middle that is darker than both of its ends.
fn has_dark_mark(column: &[[u8; 3]]) -> bool {
    let light = |colour: &[u8; 3]| colour.iter().map(|part| u16::from(*part)).sum::<u16>();
    let ends = light(&column[0]).min(light(&column[column.len() - 1]));
    let middle = column.len() / 3..column.len() * 2 / 3;
    let darkest = column[middle].iter().map(light).min();
    darkest.is_some_and(|dark| dark + 3 * u16::from(VISIBLE) <= ends)
}

/// Colours at `places`, when the camera looks down at `target`.
fn colours_at(world: &mut BddWorld, target: Point3, places: &[Point3]) -> Vec<f64> {
    look_down_at(world, target);
    colours_here(world, places)
}

/// Colours at `places`, as the camera looks now.
fn colours_here(world: &mut BddWorld, places: &[Point3]) -> Vec<f64> {
    world.settle_input();
    let areas: Vec<_> = places.iter().map(|at| area_at(world, *at)).collect();
    let pictures = pictures_at(world, &areas, 4);
    let values = pictures.concat().concat();
    values.into_iter().map(f64::from).collect()
}

/// Keep the picture at each of the `places` for `assert_marks`. The first one is the camera target.
///
/// # Example
/// `remember_places(world, "Srf1", &[[0.0; 3], [5.0, 5.0, 0.0]]);`
pub(crate) fn remember_places(world: &mut BddWorld, key: &str, places: &[Point3]) {
    let colours = colours_at(world, places[0], places);
    remember(world, &format!("places-{key}"), &colours);
}

/// The picture at each of the `places` is new when `is_new`, and else it is the kept one.
///
/// # Example
/// `assert_marks(world, "Srf1", &corners, true);`
pub(crate) fn assert_marks(world: &mut BddWorld, key: &str, places: &[Point3], is_new: bool) {
    look_down_at(world, places[0]);
    assert_marks_here(world, key, places, is_new);
}

/// As `remember_places`, but the camera does not move.
///
/// # Example
/// `remember_marks_here(world, "Srf1", &[[4.0, 5.0, 3.0]]);`
pub(crate) fn remember_marks_here(world: &mut BddWorld, key: &str, places: &[Point3]) {
    let colours = colours_here(world, places);
    remember(world, &format!("places-{key}"), &colours);
}

/// As `assert_marks`, but the camera does not move.
///
/// # Example
/// `assert_marks_here(world, "Srf1", &[[4.0, 5.0, 3.0]], true);`
pub(crate) fn assert_marks_here(world: &mut BddWorld, key: &str, places: &[Point3], is_new: bool) {
    let before = recall(world, &format!("places-{key}"));
    eventually("marks in the view", || {
        let after = colours_here(world, places);
        let size = after.len() / places.len();
        let pairs = before.chunks(size).zip(after.chunks(size));
        let changes: Vec<bool> = pairs.map(|(a, b)| is_changed(a, b)).collect();
        let message = || format!("{key}: expected new = {is_new} at {places:?}, got {changes:?}");
        let is_right = changes.iter().all(|change| *change == is_new);
        is_right.then_some(()).ok_or_else(message)
    });
}

fn is_changed(before: &[f64], after: &[f64]) -> bool {
    let mut pairs = before.iter().zip(after);
    pairs.any(|(a, b)| (a - b).abs() >= f64::from(VISIBLE))
}

/// The shape of the mark at a station of a continuity check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StationMark {
    /// The station does not have the continuity.
    HollowTriangle,
    /// The station has the continuity.
    FilledCircle,
}

/// Half of the size in pixels of the area with a mark.
const MARK_REACH: i16 = 7;

/// The mark in a square picture of a station. Only its own pixels have a clear color. A triangle
/// goes around a middle without color; a circle is small and has its color in the middle.
fn station_mark(picture: &[[u8; 3]], side: usize) -> Option<StationMark> {
    let is_mark = |at: &usize| {
        let colour = picture[*at];
        let [low, high] = [colour.iter().min(), colour.iter().max()];
        low.zip(high).is_some_and(|(low, high)| high - low > 90)
    };
    let away = |at: usize| {
        (at % side)
            .abs_diff(side / 2)
            .max((at / side).abs_diff(side / 2))
    };
    let marked: Vec<usize> = (0..picture.len()).filter(is_mark).map(away).collect();
    let near = marked.iter().filter(|away| **away <= 1).count();
    let far = marked.iter().filter(|away| **away >= 4).count();
    match (near, far) {
        (0, 4..) => Some(StationMark::HollowTriangle),
        (4.., 0) => Some(StationMark::FilledCircle),
        _ => None,
    }
}

/// The view shows the `wanted` mark at the station `at`, as the camera looks now.
///
/// # Example
/// `assert_station_mark(world, [5.0, 0.0, 0.0], StationMark::FilledCircle);`
pub(crate) fn assert_station_mark(world: &mut BddWorld, at: Point3, wanted: StationMark) {
    world.settle_input();
    eventually("the mark of a station", || {
        let [x, y] = pixel_of(world, at);
        let side = 2 * MARK_REACH + 1;
        let area = [x - MARK_REACH, y - MARK_REACH, side, side];
        let picture = pictures_at(world, &[area], side as usize).remove(0);
        let found = station_mark(&picture, side as usize);
        let message = || format!("{at:?}: expected {wanted:?}, got {found:?} in {picture:?}");
        (found == Some(wanted)).then_some(()).ok_or_else(message)
    });
}

/// The view shows the edge through `at` in red, as the camera looks now, or in another color when not
/// `red`.
///
/// # Example
/// `assert_red_edge(world, [5.0, 10.0, 10.0], true);`
pub(crate) fn assert_red_edge(world: &mut BddWorld, at: Point3, red: bool) {
    eventually("the color of an edge", || {
        let area = area_at(world, at);
        let colours = pictures_at(world, &[area], usize::from(EDGE_SAMPLES)).remove(0);
        let count = colours.iter().filter(|it| is_red(**it)).count();
        let message = || format!("edge at {at:?} cm: expected red = {red}, got {colours:?}");
        ((count > 0) == red).then_some(()).ok_or_else(message)
    });
}

/// The view shows each part of the face around `at` in red, as the camera looks now, or no part of it
/// when not `red`.
///
/// # Example
/// `assert_red_face(world, [2.5, 2.5, 0.0], true);`
pub(crate) fn assert_red_face(world: &mut BddWorld, at: Point3, red: bool) {
    eventually("the color of a face", || {
        let area = area_at(world, at);
        let colours = pictures_at(world, &[area], usize::from(EDGE_SAMPLES)).remove(0);
        let is_right = colours.iter().all(|it| is_red(*it) == red);
        let message = || format!("face at {at:?} cm: expected red = {red}, got {colours:?}");
        is_right.then_some(()).ok_or_else(message)
    });
}

/// A much stronger red than green and blue, thus no shade of the gray model or of its selection.
fn is_red([red, green, blue]: [u8; 3]) -> bool {
    let other = i32::from(green.max(blue));
    i32::from(red) > 150 && i32::from(red) - other > 100
}

/// Bounds of the view window with the title `name`.
///
/// # Example
/// `let top = window_area(world, "Top");`
pub(crate) fn window_area(world: &BddWorld, name: &str) -> [i16; 4] {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let titled = nodes.iter().filter(|node| node.name == name);
    let sized = titled.filter_map(|node| node.bounds);
    let size = |bounds: &[i16; 4]| i32::from(bounds[2]) * i32::from(bounds[3]);
    let largest = sized.max_by_key(size);
    largest.unwrap_or_else(|| panic!("expected a view window with the title {name:?}"))
}

/// The part of the screen that shows the model. The view has no accessible node of its own.
///
/// # Example
/// `let [left, top, width, height] = view_area(world);`
pub(crate) fn view_area(world: &BddWorld) -> [i16; 4] {
    let window = world.window_bounds().expect("bounds of the window");
    inside(window)
}

fn inside([left, top, width, height]: [i16; 4]) -> [i16; 4] {
    let size = [width - BROWSER_PX, height - RIBBON_PX - BELOW_PX];
    [left + BROWSER_PX, top + RIBBON_PX, size[0], size[1]]
}

/// Number of steps between dark and bright along the middle row of `area`. Each line of a grid that
/// goes up makes two steps, and an empty view makes none.
///
/// # Example
/// `let count = steps_across(world, window_area(world, "Top"));`
pub(crate) fn steps_across(world: &mut BddWorld, [left, top, width, height]: [i16; 4]) -> usize {
    world.settle_input();
    let side = width as usize;
    let row = [left, top + height / 2, width, 1];
    let picture = pictures_at(world, &[row], side).remove(0);
    let pairs = picture[..side].windows(2);
    pairs.filter(|pair| differs(pair[0], pair[1])).count()
}

/// The first and the last column with a body in the row through the middle of the window. The parts
/// of the window at the sides of the view are not in this row.
///
/// # Example
/// `let [first, last] = drawn_columns(world);`
pub(crate) fn drawn_columns(world: &mut BddWorld) -> [usize; 2] {
    world.settle_input();
    let [left, top, width, height] = world.window_bounds().expect("bounds of the window");
    let side = (2 * HALF_ROW) as usize;
    let row = [
        left + width / 2 - HALF_ROW,
        top + height / 2,
        2 * HALF_ROW,
        1,
    ];
    let picture = pictures_at(world, &[row], side).remove(0);
    let row = &picture[..side];
    let is_drawn = |colour: &[u8; 3]| differs(*colour, row[0]);
    let first = row.iter().position(is_drawn);
    let last = row.iter().rposition(is_drawn);
    let columns = first.zip(last);
    let (first, last) = columns.unwrap_or_else(|| panic!("expected a body in the middle row"));
    [first, last]
}

/// Distance in pixels from the middle of the view up to the nearest line above it.
///
/// # Example
/// `let height = height_of_line(world, [0.0; 3]);`
pub(crate) fn height_of_line(world: &mut BddWorld, middle: Point3) -> usize {
    world.settle_input();
    let [x, y] = pixel_of(world, middle);
    let above = y - view_area(world)[1];
    let side = above as usize;
    let picture = pictures_at(world, &[[x, y - above, 1, above]], side).remove(0);
    let column: Vec<_> = picture.into_iter().step_by(side).rev().collect();
    let first = column.iter().position(|colour| differs(*colour, column[0]));
    first.unwrap_or_else(|| panic!("expected a line above {middle:?} cm"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DARK: [u8; 3] = [20; 3];

    #[test]
    fn the_view_is_between_the_browser_and_the_bars() {
        assert_eq!(inside([240, 90, 1440, 900]), [605, 245, 1075, 690]);
    }
    const BRIGHT: [u8; 3] = [200; 3];

    #[test]
    fn only_a_strong_red_marks_an_edge() {
        assert!(is_red([242, 26, 26]));
        assert!(!is_red([200; 3]) && !is_red([220, 170, 60]));
    }

    #[test]
    fn the_width_of_a_line_is_its_longest_run() {
        let column = [DARK, DARK, BRIGHT, BRIGHT, DARK, BRIGHT, DARK];
        assert_eq!(run_of_marks(&column), 2);
        assert_eq!(run_of_marks(&[DARK; 5]), 0);
    }

    #[test]
    fn the_shape_of_a_mark_is_a_triangle_or_a_circle() {
        let side = usize::from(MARK_REACH.unsigned_abs()) * 2 + 1;
        let middle = side / 2;
        let picture = |is_mark: &dyn Fn(usize, usize) -> bool| {
            let at = |index: usize| is_mark(index % side, index / side);
            let colour = |index| if at(index) { [242, 64, 51] } else { [128; 3] };
            (0..side * side).map(colour).collect::<Vec<_>>()
        };
        let line = picture(&|x, y| y == middle + 5 && x.abs_diff(middle) <= 6);
        let dot = picture(&|x, y| x.abs_diff(middle) <= 1 && y.abs_diff(middle) <= 1);
        let empty = picture(&|_, _| false);
        let marks = [line, dot, empty].map(|it| station_mark(&it, side));
        let (hollow, filled) = (StationMark::HollowTriangle, StationMark::FilledCircle);
        assert_eq!(marks, [Some(hollow), Some(filled), None]);
    }

    #[test]
    fn only_a_dark_pixel_in_the_middle_is_ink() {
        let mut column = [BRIGHT; 9];
        assert!(!has_dark_mark(&column));
        column[4] = DARK;
        assert!(has_dark_mark(&column));
        // A step from a bright face to a dark face is not a line.
        column[4..].fill(DARK);
        assert!(!has_dark_mark(&column));
    }

    #[test]
    fn a_small_difference_is_no_change() {
        assert!(!is_changed(&[20.0, 30.0], &[25.0, 30.0]));
        assert!(is_changed(&[20.0, 30.0], &[20.0, 90.0]));
    }
}
