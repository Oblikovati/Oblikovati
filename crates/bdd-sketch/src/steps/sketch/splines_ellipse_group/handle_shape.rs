// SPDX-License-Identifier: GPL-2.0-only
//! The curve and the glyph beside the middle fit point of an interpolation spline, read from the
//! picture of the window (#4430). The contract tells neither the shape nor the glyph.

use super::{
    super::{format_text_group::curve_format::is_colored, pick},
    spline_draw,
};
use crate::{steps::drawing::frame_probe::pictures_at, wait::wait_for, world::BddWorld};
use std::time::Duration;

type Pixel = [i16; 2];

const PICTURE_TIME: Duration = Duration::from_secs(3);
/// The curve is measured this far to the left and to the right of the point, in centimeters.
const BESIDE_CM: f64 = 1.0;
/// The curve is searched down to this distance below the point, in centimeters.
const DEPTH_CM: f64 = 0.9;
/// A smaller change of the depth is not visible, and a larger one is a different curve, in pixels.
const VISIBLE: f64 = 3.0;
const SAME: f64 = 1.5;
/// The radii of the search for the glyph, in pixels. The marker of the point is smaller.
const RADII: std::ops::RangeInclusive<i16> = 7..=40;
const RING_SAMPLES: usize = 48;
/// The part of a circle that the glyph covers. The curve and the handle line cross a circle only.
const RING_SHARE: f64 = 0.85;
/// The names of the kept depths in the state of the scenario.
const ROUNDED: &str = "depth of the rounded curve";
const FLAT: &str = "depth of the flat curve";

/// Keep how deep the curve is beside its middle point while it is rounded.
///
/// # Example
/// `handle_shape::note_rounded(world)`
pub(super) fn note_rounded(world: &mut BddWorld) {
    let depth = depth(world);
    keep(world, ROUNDED, depth);
}

/// The curve stays nearer to its middle tangent than the noted rounded curve. Its depth is kept.
///
/// # Example
/// `handle_shape::is_flatter(world)`
pub(super) fn is_flatter(world: &mut BddWorld) {
    let rounded = kept(world, ROUNDED);
    let flat = settled_depth(world, |depth| rounded - depth >= VISIBLE);
    assert!(
        rounded - flat >= VISIBLE,
        "curve beside the middle point: expected flatter than {rounded:.1} px, got {flat:.1} px"
    );
    keep(world, FLAT, flat);
}

/// The curve has the depth of the noted rounded curve again.
///
/// # Example
/// `handle_shape::is_rounded_again(world)`
pub(super) fn is_rounded_again(world: &mut BddWorld) {
    returns_to(world, ROUNDED);
}

/// The curve has the depth of the noted flat curve again.
///
/// # Example
/// `handle_shape::is_flat_again(world)`
pub(super) fn is_flat_again(world: &mut BddWorld) {
    returns_to(world, FLAT);
}

fn returns_to(world: &mut BddWorld, name: &str) {
    let wanted = kept(world, name);
    let found = settled_depth(world, |depth| (depth - wanted).abs() <= SAME);
    assert!(
        (found - wanted).abs() <= SAME,
        "{name}: expected {wanted:.1} px again, got {found:.1} px"
    );
}

/// The picture has a circle around the middle fit point, or it has none.
///
/// # Example
/// `handle_shape::glyph_is_shown(world, true)`
pub(super) fn glyph_is_shown(world: &mut BddWorld, shown: bool) {
    pick::look_at_sketch(world);
    let center = pick::pixel_at(world, spline_draw::middle_point_cm(world));
    let circles: Vec<Pixel> = RADII.flat_map(|radius| circle(center, radius)).collect();
    let mut best = 0.0;
    let settled = wait_for(PICTURE_TIME, || {
        best = fullest_circle(&drawn(world, &circles));
        ((best >= RING_SHARE) == shown).then_some(())
    });
    assert!(
        settled.is_some(),
        "circular glyph: expected shown = {shown}, but {best:.2} of a circle is drawn"
    );
}

fn circle([x, y]: Pixel, radius: i16) -> impl Iterator<Item = Pixel> {
    (0..RING_SAMPLES).map(move |index| {
        let (sin, cos) = (index as f64 / RING_SAMPLES as f64 * std::f64::consts::TAU).sin_cos();
        let along = |part: f64| (part * f64::from(radius)).round() as i16;
        [x + along(cos), y + along(sin)]
    })
}

/// The largest drawn part of one of the circles, each with `RING_SAMPLES` places.
fn fullest_circle(drawn: &[bool]) -> f64 {
    let circles = drawn.chunks(RING_SAMPLES);
    let shares = circles.map(|places| {
        let covered = places.iter().filter(|is_drawn| **is_drawn).count();
        covered as f64 / RING_SAMPLES as f64
    });
    shares.fold(0.0, f64::max)
}

/// Each place with a color of the sketch near it, all from one picture.
fn drawn(world: &mut BddWorld, pixels: &[Pixel]) -> Vec<bool> {
    let areas: Vec<[i16; 4]> = pixels.iter().map(|[x, y]| [x - 1, y - 1, 3, 3]).collect();
    let pictures = pictures_at(world, &areas, 3);
    let has_ink = |colors: &Vec<_>| colors.iter().any(is_colored);
    pictures.iter().map(has_ink).collect()
}

fn settled_depth(world: &mut BddWorld, fits: impl Fn(f64) -> bool) -> f64 {
    let mut found = 0.0;
    wait_for(PICTURE_TIME, || {
        found = depth(world);
        fits(found).then_some(())
    });
    found
}

/// How far the curve is below its middle point, in pixels: the mean of the two sides.
fn depth(world: &mut BddWorld) -> f64 {
    pick::look_at_sketch(world);
    let [x, y] = spline_draw::middle_point_cm(world);
    let sides = [-BESIDE_CM, BESIDE_CM].map(|beside| {
        let [top, bottom] = [y, y - DEPTH_CM].map(|height| [x + beside, height]);
        let ends = pick::pixels_at(world, &[top, bottom]);
        let column: Vec<Pixel> = (ends[0][1]..=ends[1][1])
            .map(|row| [ends[0][0], row])
            .collect();
        lowest(&drawn(world, &column)).unwrap_or_else(|| panic!("no curve in {ends:?}"))
    });
    (sides[0] + sides[1]) / 2.0
}

/// The last drawn row of a column. The handle line is on the tangent, thus above the curve.
fn lowest(column: &[bool]) -> Option<f64> {
    column
        .iter()
        .rposition(|is_drawn| *is_drawn)
        .map(|row| row as f64)
}

fn keep(world: &mut BddWorld, name: &str, depth: f64) {
    world.sketch.kv.insert(name.into(), depth.to_string());
}

fn kept(world: &BddWorld, name: &str) -> f64 {
    let text = world.sketch.kv.get(name);
    let text = text.unwrap_or_else(|| panic!("{name}: expected a step that keeps it"));
    text.parse().expect("a kept depth in pixels")
}

#[cfg(test)]
mod tests {
    use super::{RING_SAMPLES, circle, fullest_circle, lowest};

    #[test]
    fn only_a_full_circle_is_a_glyph() {
        let crossed: Vec<bool> = (0..RING_SAMPLES).map(|place| place % 12 == 0).collect();
        let full = vec![true; RING_SAMPLES];
        assert!(fullest_circle(&crossed) < 0.1);
        assert_eq!(fullest_circle(&[crossed, full].concat()), 1.0);
    }

    #[test]
    fn the_curve_is_the_lowest_line_of_a_column() {
        assert_eq!(lowest(&[true, false, false, true, false]), Some(3.0));
        assert_eq!(lowest(&[false, false]), None);
    }

    #[test]
    fn a_circle_goes_around_its_center() {
        let places: Vec<_> = circle([100, 50], 10).collect();
        assert_eq!([places[0], places[RING_SAMPLES / 2]], [[110, 50], [90, 50]]);
    }
}
