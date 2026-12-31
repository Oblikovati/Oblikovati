// SPDX-License-Identifier: GPL-2.0-only
//! How the view draws one curve (#4430): its color, its pattern, and its width.

use super::{
    curve_format::{PATTERN_TIME, drawn_share, is_colored},
    format_tool,
};
use crate::{
    steps::{
        drawing::frame_probe::pictures_at,
        sketch::{
            dimensions_group::line_tool,
            pick::{self, Target},
            shared_asserts::active_sketch_entities,
            view_colors::{Color, PURPLE, area_shows, is_near},
        },
    },
    wait::wait_for,
    world::BddWorld,
};
use oblikovati_bdd_core::steps::sketch::pick::framing::extent;
use std::f64::consts::TAU;

type Place = [f64; 2];

/// Samples along a curve for its pattern: more than one for each gap.
const PATTERN_SAMPLES: usize = 160;
const COLOR_SAMPLES: usize = 24;
/// The part of the samples with the color of a broken curve is at least this large.
const COLORED_SHARE: f64 = 0.25;
/// The part of a continuous curve that a mark can hide.
const CONTINUOUS_SHARE: f64 = 0.95;
const BROKEN_SHARE: [f64; 2] = [0.2, 0.93];
/// The parts of a line that its end points do not cover.
const LINE_PARTS: [f64; 2] = [0.12, 0.88];
/// Half of the side of the picture that shows the width of a curve, in pixels.
const WIDTH_REACH: i16 = 10;
/// A thick curve has this many times more ink than a usual one.
const THICK: f64 = 2.0;

/// A curve of the scenarios for the formats.
#[derive(Clone, Copy, Debug)]
pub(super) enum Curve {
    UpperCircle,
    LowerCircle,
    /// The line with this number.
    Line(usize),
}

impl Curve {
    /// The place at `part` of the curve, from 0 to 1.
    fn at(self, world: &BddWorld) -> impl Fn(f64) -> Place {
        let shape = match self {
            Self::Line(number) => Shape::Line(line_tool::ends(world, number)),
            Self::UpperCircle => Shape::Circle(circles(world).remove(0)),
            Self::LowerCircle => Shape::Circle(circles(world).pop().expect("two circles")),
        };
        move |part| shape.at(part)
    }

    /// Where the pointer selects the curve, away from its middle and from its ends.
    ///
    /// # Example
    /// `pick::click(world, Curve::Line(0).target(world))`
    pub(super) fn target(self, world: &BddWorld) -> Target {
        Target::At(self.at(world)(0.3))
    }

    fn places(self, world: &BddWorld, count: usize) -> Vec<Place> {
        let at = self.at(world);
        let part = |index: usize| (index as f64 + 0.5) / count as f64;
        (0..count).map(|index| at(part(index))).collect()
    }
}

/// The line that a scenario draws, after the line of the fixture.
pub(super) const NEW_LINE: Curve = Curve::Line(1);

/// Look at all lines and circles. The free points of a fixture can be far away.
fn look_at_curves(world: &BddWorld) {
    let mut rows = active_sketch_entities(world);
    rows.retain(|row| row.kind != "point");
    let (middle, size) = extent(&rows).expect("curves in the sketch");
    pick::look_at_area(world, middle, size * MARGIN);
}

/// Look at the curves, and move the pointer away: the curve below it has a color of its own.
fn look_from_away(world: &mut BddWorld) {
    look_at_curves(world);
    pick::hover(world, Target::Empty);
}

/// The view is this many times larger than the curves, thus the new line has a place too.
const MARGIN: f64 = 1.3;

/// The top edge and the other edges of the first rectangle of `geometry-properties/start.opd`,
/// and its two free segments.
pub(super) const TOP_EDGE: Curve = Curve::Line(2);
pub(super) const OTHER_EDGES: [Curve; 3] = [Curve::Line(0), Curve::Line(1), Curve::Line(3)];
pub(super) const UPPER: Curve = Curve::Line(8);
pub(super) const LOWER: Curve = Curve::Line(9);

/// Select `curve` with the pointer and open the Format window.
///
/// # Example
/// `format_picture::select(world, Curve::LowerCircle)`
pub(super) fn select(world: &mut BddWorld, curve: Curve) {
    look_at_curves(world);
    let target = curve.target(world);
    format_tool::open_for(world, target);
}

/// `curve` has the usual color and width, and no gaps.
///
/// # Example
/// `format_picture::is_plain(world, Curve::LowerCircle)`
pub(super) fn is_plain(world: &mut BddWorld, curve: Curve) {
    has_color(world, curve, PURPLE);
    is_broken(world, curve, false);
    is_thick(world, curve, Curve::UpperCircle, false);
}

enum Shape {
    Line([Place; 2]),
    Circle((Place, f64)),
}

impl Shape {
    fn at(&self, part: f64) -> Place {
        match self {
            Self::Line([from, to]) => {
                let part = LINE_PARTS[0] + (LINE_PARTS[1] - LINE_PARTS[0]) * part;
                [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * part)
            }
            Self::Circle((center, radius)) => {
                let (sin, cos) = (part * TAU).sin_cos();
                [center[0] + radius * cos, center[1] + radius * sin]
            }
        }
    }
}

/// The center and the radius of each circle, from the highest one to the lowest one.
fn circles(world: &BddWorld) -> Vec<(Place, f64)> {
    let rows = active_sketch_entities(world);
    let circles = rows.iter().filter(|row| row.kind == "circle");
    let mut found: Vec<(Place, f64)> = circles
        .map(|row| {
            let center = row.points.iter().flatten().flatten().next();
            let center = center.expect("the center of the circle");
            ([center[0], center[1]], row.radius)
        })
        .collect();
    assert_eq!(found.len(), 2, "sketch: expected two circles");
    found.sort_by(|one, other| other.0[1].total_cmp(&one.0[1]));
    found
}

/// The view draws `curve` in `color`, and in no other of the colors that the scenarios use.
///
/// # Example
/// `format_picture::has_color(world, Curve::UpperCircle, view_colors::RED)`
pub(super) fn has_color(world: &mut BddWorld, curve: Curve, color: Color) {
    look_from_away(world);
    let places = curve.places(world, COLOR_SAMPLES);
    let pixels = pick::pixels_at(world, &places);
    let mut shares = [0.0; 2];
    let settled = wait_for(PATTERN_TIME, || {
        shares = [
            color_share(world, &pixels, color),
            color_share(world, &pixels, PURPLE),
        ];
        let is_only = color == PURPLE || shares[1] == 0.0;
        (shares[0] >= COLORED_SHARE && is_only).then_some(())
    });
    assert!(
        settled.is_some(),
        "{curve:?}: expected the color {color:?}; parts with it and with the default: {shares:?}"
    );
}

fn color_share(world: &mut BddWorld, pixels: &[[i16; 2]], color: Color) -> f64 {
    let areas: Vec<[i16; 4]> = pixels.iter().map(|[x, y]| [x - 2, y - 2, 5, 5]).collect();
    let pictures = pictures_at(world, &areas, 5);
    let has_it = |near: &&Vec<Color>| near.iter().any(|seen| is_near(*seen, color));
    pictures.iter().filter(has_it).count() as f64 / pixels.len() as f64
}

/// The view draws `curve` as a broken line, or as a continuous one.
///
/// # Example
/// `format_picture::is_broken(world, Curve::Line(0), true)`
pub(super) fn is_broken(world: &mut BddWorld, curve: Curve, broken: bool) {
    look_from_away(world);
    let places = curve.places(world, PATTERN_SAMPLES);
    let pixels = pick::pixels_at(world, &places);
    let mut share = 0.0;
    let settled = wait_for(PATTERN_TIME, || {
        share = drawn_share(world, &pixels);
        let fits = match broken {
            true => (BROKEN_SHARE[0]..BROKEN_SHARE[1]).contains(&share),
            false => share >= CONTINUOUS_SHARE,
        };
        fits.then_some(())
    });
    assert!(
        settled.is_some(),
        "{curve:?}: expected broken = {broken}, but {share:.2} of it is drawn"
    );
}

/// `curve` is drawn thicker than `usual`, or it has nearly the same width.
///
/// # Example
/// `format_picture::is_thick(world, Curve::LowerCircle, Curve::UpperCircle, true)`
pub(super) fn is_thick(world: &mut BddWorld, curve: Curve, usual: Curve, thick: bool) {
    look_from_away(world);
    let mut ink = [0.0; 2];
    let settled = wait_for(PATTERN_TIME, || {
        ink = [curve, usual].map(|curve| ink_of(world, curve));
        ((ink[0] >= THICK * ink[1]) == thick).then_some(())
    });
    assert!(
        settled.is_some(),
        "width of {curve:?}: expected thick = {thick}, got the ink {ink:?} beside {usual:?}"
    );
}

/// The largest number of colored pixels in one of the pictures along the curve. The gaps of a
/// pattern have none.
fn ink_of(world: &mut BddWorld, curve: Curve) -> f64 {
    let places = curve.places(world, COLOR_SAMPLES);
    let side = 2 * WIDTH_REACH + 1;
    let area = |[x, y]: [i16; 2]| [x - WIDTH_REACH, y - WIDTH_REACH, side, side];
    let areas: Vec<_> = pick::pixels_at(world, &places)
        .into_iter()
        .map(area)
        .collect();
    let pictures = pictures_at(world, &areas, side as usize);
    let ink = |near: &Vec<Color>| near.iter().filter(|seen| is_colored(seen)).count();
    pictures.iter().map(ink).max().unwrap_or_default() as f64
}

/// The color dialog shows `color` in its preview.
///
/// # Example
/// `format_picture::preview_is(world, view_colors::RED)`
pub(super) fn preview_is(world: &mut BddWorld, color: Color) {
    let preview = world.find_widget("Color Preview").expect("the preview");
    let [left, top, width, height] = preview.bounds.expect("place of the preview");
    let place = [left + width / 4, top + height / 4, width / 2, height / 2];
    area_shows(world, place, color, true);
}

/// The sample of the line in the row `name` of the open list has gaps, or it has none.
///
/// # Example
/// `format_picture::sample_is_broken(world, "Dashed", true)`
pub(super) fn sample_is_broken(world: &mut BddWorld, name: &str, broken: bool) {
    let [left, top, width, height] = format_tool::row_place(world, name);
    let middle = top + height / 2;
    let pixels = (left + width - SAMPLE_PIXELS..left + width - 2).map(|x| [x, middle - 1, 1, 3]);
    let pictures = pictures_at(world, &pixels.collect::<Vec<_>>(), 3);
    let has_ink = |near: &&Vec<Color>| near.iter().flatten().any(|part| *part >= INK);
    let share = pictures.iter().filter(has_ink).count() as f64 / pictures.len() as f64;
    let fits = match broken {
        true => (BROKEN_SHARE[0]..BROKEN_SHARE[1]).contains(&share),
        false => share >= CONTINUOUS_SHARE,
    };
    assert!(
        fits,
        "sample {name:?}: expected broken = {broken}, but {share:.2} of it has ink"
    );
}

/// The part of a sample at the end of its row, and the least brightness of its line.
const SAMPLE_PIXELS: i16 = 40;
const INK: u8 = 170;

#[cfg(test)]
mod tests {
    use super::Shape;

    #[test]
    fn a_place_is_on_the_curve_and_away_from_the_ends_of_a_line() {
        let line = Shape::Line([[0.0, 1.0], [10.0, 1.0]]);
        assert_eq!(line.at(0.5), [5.0, 1.0]);
        assert!(line.at(0.0)[0] > 1.0);
        let circle = Shape::Circle(([1.0, 2.0], 0.5));
        assert_eq!(circle.at(0.0), [1.5, 2.0]);
    }
}
