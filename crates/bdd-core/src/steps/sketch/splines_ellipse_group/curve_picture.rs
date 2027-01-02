// SPDX-License-Identifier: GPL-2.0-only
//! The drawn shape of an interpolation spline (#4430). Close Spline and Fit Method keep the fit
//! points, and the contract does not tell the curve between them, thus the picture is the proof.

use crate::steps::drawing::frame_probe::pictures_at;
use crate::steps::sketch::format_text_group::curve_format::is_colored;
use crate::steps::sketch::pick;
use crate::steps::sketch::shared_asserts::entity_points_cm;
use crate::steps::sketch::splines_ellipse_group::spline_draw;
use crate::world::BddWorld;

pub type Pixel = [i16; 2];

/// The drawn rows of each column.
pub type Picture = Vec<Vec<i16>>;

/// The name of the kept picture in the state of the scenario.
pub const PICTURE: &str = "picture of the spline";

/// The columns of the picture between the outer fit points.
pub const COLUMNS: i16 = 9;

/// The curve can go this far out of the box of its fit points, as a part of the box.
pub const MARGIN: f64 = 0.4;

/// A curve that moved less than this, in pixels, has the same shape.
pub const MOVED: i16 = 3;

/// Keep the picture of the first spline before a command changes its shape.
///
/// # Example
/// `curve_picture::note(world)`
pub fn note(world: &mut BddWorld) {
    let picture = picture(world);
    let text = serde_json::to_string(&picture).expect("picture as JSON");
    world.sketch.kv.insert(PICTURE.into(), text);
}

pub fn fit_pixels(world: &mut BddWorld) -> Vec<Pixel> {
    let splines = spline_draw::splines(world);
    let first = splines.first().expect("a spline in the sketch");
    pick::pixels_at(world, &entity_points_cm(first))
}

pub fn picture(world: &mut BddWorld) -> Picture {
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
pub fn lines_of(points: &[Pixel]) -> [Vec<i16>; 2] {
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
pub fn drawn(world: &mut BddWorld, places: &[Pixel]) -> Vec<bool> {
    let areas: Vec<[i16; 4]> = places.iter().map(|[x, y]| [*x, *y, 1, 1]).collect();
    let pictures = pictures_at(world, &areas, 1);
    pictures
        .iter()
        .map(|near| near.iter().any(is_colored))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::lines_of;

    #[test]
    fn the_columns_are_between_the_outer_points() {
        let [columns, rows] = lines_of(&[[0, 10], [100, 110]]);
        assert_eq!((columns[0], columns[8], columns.len()), (10, 90, 9));
        assert!(rows[0] < 10 && rows[rows.len() - 1] > 110);
    }
}
