// SPDX-License-Identifier: GPL-2.0-only
//! The drawn shape of an interpolation spline (#4430). Close Spline and Fit Method keep the fit
//! points, and the contract does not tell the curve between them, thus the picture is the proof.

use super::{
    super::{format_text_group::curve_format::is_colored, pick, shared_asserts::entity_points_cm},
    spline_draw,
};
use crate::{steps::drawing::frame_probe::pictures_at, wait::wait_for, world::BddWorld};
use std::time::Duration;

type Pixel = [i16; 2];
/// The drawn rows of each column.
type Picture = Vec<Vec<i16>>;

const PICTURE_TIME: Duration = Duration::from_secs(3);
/// The name of the kept picture in the state of the scenario.
const PICTURE: &str = "picture of the spline";
/// The columns of the picture between the outer fit points.
const COLUMNS: i16 = 9;
/// The curve can go this far out of the box of its fit points, as a part of the box.
const MARGIN: f64 = 0.4;
/// A curve that moved less than this, in pixels, has the same shape.
const MOVED: i16 = 3;
/// The marker of a point covers these places around its center. A curve covers only two of them.
const MARKER: [Pixel; 4] = [[-2, 0], [2, 0], [0, -2], [0, 2]];

/// Keep the picture of the first spline before a command changes its shape.
///
/// # Example
/// `curve_picture::note(world)`
pub(super) fn note(world: &mut BddWorld) {
    let picture = picture(world);
    let text = serde_json::to_string(&picture).expect("picture as JSON");
    world.sketch.kv.insert(PICTURE.into(), text);
}

/// The drawn curve is different from the noted one.
///
/// # Example
/// `curve_picture::is_reshaped(world)` after Close Spline.
pub(super) fn is_reshaped(world: &mut BddWorld) {
    let noted = noted(world);
    let changed = wait_for(PICTURE_TIME, || {
        is_different(&noted, &picture(world)).then_some(())
    });
    assert!(
        changed.is_some(),
        "spline: expected a new shape of the curve, got the old one"
    );
}

/// The drawn curve is the noted one.
///
/// # Example
/// `curve_picture::is_kept(world)` after Escape in the menu.
pub(super) fn is_kept(world: &mut BddWorld) {
    let noted = noted(world);
    let same = wait_for(PICTURE_TIME, || {
        (!is_different(&noted, &picture(world))).then_some(())
    });
    assert!(
        same.is_some(),
        "spline: expected the noted shape of the curve, got a new one"
    );
}

fn noted(world: &BddWorld) -> Picture {
    let noted = world.sketch.kv.get(PICTURE);
    let noted = noted.expect("spline: expected an earlier step that opens the menu of its curve");
    serde_json::from_str(noted).expect("picture as JSON")
}

/// The view shows the marker of each fit point.
///
/// # Example
/// `curve_picture::has_markers(world)`
pub(super) fn has_markers(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let centers = fit_pixels(world);
    let places: Vec<Pixel> = centers
        .iter()
        .flat_map(|[x, y]| MARKER.map(|[right, down]| [x + right, y + down]))
        .collect();
    let drawn = drawn(world, &places);
    let whole = drawn
        .chunks(MARKER.len())
        .all(|marker| marker.iter().all(|part| *part));
    assert!(
        whole,
        "markers at {centers:?}: expected all, drawn parts {drawn:?}"
    );
}

fn fit_pixels(world: &mut BddWorld) -> Vec<Pixel> {
    let splines = spline_draw::splines(world);
    let first = splines.first().expect("a spline in the sketch");
    pick::pixels_at(world, &entity_points_cm(first))
}

fn picture(world: &mut BddWorld) -> Picture {
    pick::look_at_sketch(world);
    let [columns, rows] = lines_of(&fit_pixels(world));
    let places: Vec<Pixel> = columns
        .iter()
        .flat_map(|x| rows.iter().map(|y| [*x, *y]))
        .collect();
    let drawn = drawn(world, &places);
    let of_column = |column: &[bool]| {
        let marked = rows.iter().zip(column).filter(|(_, is_drawn)| **is_drawn);
        marked.map(|(row, _)| *row).collect()
    };
    drawn.chunks(rows.len()).map(of_column).collect()
}

/// The columns between the fit points, and the rows of the box with its margin.
fn lines_of(points: &[Pixel]) -> [Vec<i16>; 2] {
    let range = |axis: usize| {
        let values = points.iter().map(|point| point[axis]);
        let least = values.clone().min().expect("fit points");
        (least, values.max().expect("fit points"))
    };
    let ((left, right), (top, bottom)) = (range(0), range(1));
    let margin = (f64::from(bottom - top) * MARGIN) as i16 + MOVED;
    let step = (right - left) / (COLUMNS + 1);
    let columns = (1..=COLUMNS).map(|index| left + index * step).collect();
    [columns, (top - margin..=bottom + margin).collect()]
}

/// Each place with a color of the sketch, all from one picture.
fn drawn(world: &mut BddWorld, places: &[Pixel]) -> Vec<bool> {
    let areas: Vec<[i16; 4]> = places.iter().map(|[x, y]| [*x, *y, 1, 1]).collect();
    let pictures = pictures_at(world, &areas, 1);
    pictures
        .iter()
        .map(|near| near.iter().any(is_colored))
        .collect()
}

/// A drawn row of one picture is away from all drawn rows of the same column in the other one.
fn is_different(first: &Picture, second: &Picture) -> bool {
    let away = |rows: &[i16], others: &[i16]| {
        let near = |row: &i16| others.iter().any(|other| (row - other).abs() < MOVED);
        rows.iter().any(|row| !near(row))
    };
    let mut columns = first.iter().zip(second);
    columns.any(|(one, other)| away(one, other) || away(other, one))
}

#[cfg(test)]
mod tests {
    use super::{is_different, lines_of};

    #[test]
    fn a_curve_is_different_when_it_moves_in_one_column() {
        let noted = vec![vec![100, 101], vec![120]];
        assert!(!is_different(&noted, &vec![vec![101, 102], vec![121]]));
        assert!(is_different(&noted, &vec![vec![100], vec![126]]));
        assert!(is_different(&noted, &vec![vec![100, 140], vec![120]]));
    }

    #[test]
    fn the_columns_are_between_the_outer_points() {
        let [columns, rows] = lines_of(&[[0, 10], [100, 110]]);
        assert_eq!((columns[0], columns[8], columns.len()), (10, 90, 9));
        assert!(rows[0] < 10 && rows[rows.len() - 1] > 110);
    }
}
