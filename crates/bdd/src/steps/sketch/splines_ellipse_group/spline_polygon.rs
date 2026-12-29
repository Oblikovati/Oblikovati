// SPDX-License-Identifier: GPL-2.0-only
//! The control polygon and the curve of a planar control-vertex spline in the picture of the
//! window (#4430). The first spline of the sketch is the one in work.

use super::{
    super::{format_text_group::curve_format::drawn_share, pick},
    ellipse_pick::{covered_areas, is_covered},
    spline_draw,
    spline_math::curve_samples,
};
use crate::{wait::wait_for, world::BddWorld};
use std::time::Duration;

type Place = [f64; 2];
type Pixel = [i16; 2];

const PICTURE_TIME: Duration = Duration::from_secs(3);
/// Samples on each leg of the polygon, between the marks of its two vertices.
const LEG_SAMPLES: usize = 90;
const LEG_PARTS: [f64; 2] = [0.15, 0.85];
const CURVE_SAMPLES: usize = 200;
/// A sample of a leg that is nearer to the curve than this shows the curve, in pixels.
const CURVE_SPACE: f64 = 9.0;
/// The part of the samples that the dots of a visible leg cover, and the most for a hidden one.
const DOTTED_SHARE: f64 = 0.25;
const HIDDEN_SHARE: f64 = 0.05;
/// The part of a visible curve that marks and other lines do not cover.
const CURVE_SHARE: f64 = 0.9;

/// The picture shows the dotted legs between the control vertices, or none of them.
///
/// # Example
/// `spline_polygon::is_shown(world, false)`
pub(super) fn is_shown(world: &mut BddWorld, shown: bool) {
    let pixels = leg_pixels(world);
    let fits = |share: f64| match shown {
        true => share >= DOTTED_SHARE,
        false => share <= HIDDEN_SHARE,
    };
    let share = settled_share(world, &pixels, fits);
    assert!(
        fits(share),
        "control polygon: expected shown = {shown}, but {share:.2} of its legs is drawn"
    );
}

/// The picture shows the curve of the spline.
///
/// # Example
/// `spline_polygon::curve_is_shown(world)`
pub(super) fn curve_is_shown(world: &mut BddWorld) {
    let pixels = uncovered(world, pick::pixels_at(world, &curve_places(world)));
    let share = settled_share(world, &pixels, |share| share >= CURVE_SHARE);
    assert!(
        share >= CURVE_SHARE,
        "spline: expected its curve in the view, but {share:.2} of it is drawn"
    );
}

fn settled_share(world: &mut BddWorld, pixels: &[Pixel], fits: impl Fn(f64) -> bool) -> f64 {
    let mut share = 0.0;
    wait_for(PICTURE_TIME, || {
        share = drawn_share(world, pixels);
        fits(share).then_some(())
    });
    share
}

fn curve_places(world: &BddWorld) -> Vec<Place> {
    curve_samples(&spline_draw::spline_points_cm(world), CURVE_SAMPLES)
}

/// The pixels of the legs that show neither the curve nor a menu.
fn leg_pixels(world: &BddWorld) -> Vec<Pixel> {
    let legs = pick::pixels_at(world, &leg_places(&spline_draw::spline_points_cm(world)));
    let curve = pick::pixels_at(world, &curve_places(world));
    let is_clear = |pixel: &Pixel| curve.iter().all(|at| gap(*pixel, *at) > CURVE_SPACE);
    uncovered(world, legs.into_iter().filter(is_clear).collect())
}

fn uncovered(world: &BddWorld, pixels: Vec<Pixel>) -> Vec<Pixel> {
    let areas = covered_areas(world);
    let free = pixels.into_iter().filter(|at| !is_covered(&areas, *at));
    let free: Vec<Pixel> = free.collect();
    assert!(
        !free.is_empty(),
        "spline: menus {areas:?} cover each sample"
    );
    free
}

fn leg_places(vertices: &[Place]) -> Vec<Place> {
    let [first, last] = LEG_PARTS;
    let along = move |leg: &[Place], index: usize| -> Place {
        let part = first + (last - first) * index as f64 / LEG_SAMPLES as f64;
        [0, 1].map(|axis| leg[0][axis] + (leg[1][axis] - leg[0][axis]) * part)
    };
    let legs = vertices.windows(2);
    legs.flat_map(|leg| (0..LEG_SAMPLES).map(move |index| along(leg, index)))
        .collect()
}

fn gap(a: Pixel, b: Pixel) -> f64 {
    let [x, y] = [0, 1].map(|axis| f64::from(a[axis]) - f64::from(b[axis]));
    x.hypot(y)
}

#[cfg(test)]
mod tests {
    use super::{LEG_SAMPLES, leg_places};

    #[test]
    fn the_samples_of_a_leg_stay_away_from_its_vertices() {
        let places = leg_places(&[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]]);
        assert_eq!(places.len(), 2 * LEG_SAMPLES);
        assert_eq!(places[0], [1.5, 0.0]);
        assert!(places.iter().all(|[x, y]| *x <= 8.5 || *y >= 1.5));
    }
}
