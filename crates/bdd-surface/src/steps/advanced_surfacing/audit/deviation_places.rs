// SPDX-License-Identifier: GPL-2.0-only
//! What the browser and the view show of a locator with a smallest and a largest value (#4405).

use super::notes::{recall, remember};
use crate::{
    steps::{
        advanced_surfacing::{
            audit::drawn_panels::pixel_of,
            geometry_probe::Point3,
            label_drag::locator_colors_in,
            locator_text::{assert_label_at, row_values},
        },
        shell::live_controls::eventually,
    },
    world::BddWorld,
};
use oblikovati_api::{
    types::{Point, Vector},
    wire::SetCameraArgs,
};
use std::time::Duration;

const LIMITS: [&str; 2] = ["Min", "Max"];
const NOTE: &str = "deviation-limits";
/// Largest difference in mm of a value that the browser shows.
const SAME_MM: f64 = 0.01;

/// The smallest and the largest value in mm of the locator in the browser.
pub(super) fn limits(world: &BddWorld) -> [f64; 2] {
    LIMITS.map(|name| row_values(world, &format!("{name}: "))[0])
}

pub(super) fn assert_limits(world: &BddWorld, expected: [f64; 2]) {
    eventually("the limits in the browser", || {
        let shown = limits(world);
        let is_same = (0..2).all(|at| (shown[at] - expected[at]).abs() <= SAME_MM);
        is_same
            .then_some(())
            .ok_or_else(|| format!("expected {expected:?} mm, got {shown:?}"))
    });
}

/// The place on the source and the one on the target in mm of the limit `name`.
pub(super) fn limit_places(world: &BddWorld, name: &str) -> Vec<f64> {
    let places = row_values(world, &format!("{name} from "));
    assert_eq!(
        places.len(),
        6,
        "{name}: expected two places, got {places:?}"
    );
    places
}

fn shown_limits(world: &BddWorld) -> Vec<f64> {
    let places = LIMITS.map(|name| limit_places(world, name));
    limits(world).into_iter().chain(places.concat()).collect()
}

/// Keep the two values and their places, for the check after the document is open again.
pub(super) fn keep_limits(world: &mut BddWorld) {
    let shown = shown_limits(world);
    remember(world, NOTE, &shown);
}

pub(super) fn assert_same_limits(world: &BddWorld) {
    let kept = recall(world, NOTE);
    assert_limits(world, [kept[0], kept[1]]);
}

/// The browser has the same places, and the view has each label at its place on the source.
pub(super) fn assert_same_places(world: &BddWorld) {
    let kept = recall(world, NOTE);
    let shown = shown_limits(world);
    let is_same = |(a, b): (&f64, &f64)| (a - b).abs() <= SAME_MM;
    assert!(
        kept.iter().zip(&shown).all(is_same),
        "expected {kept:?}, got {shown:?}"
    );
    for (name, start) in [("Min: ", 2), ("Max: ", 8)] {
        let place = std::array::from_fn(|axis| kept[start + axis] / 10.0);
        assert_label_at(world, name, place);
    }
}

/// Put the camera at `eye`, with the place `target` in the middle of the view.
///
/// # Example
/// `set_camera(world, [5.0, 5.0, -40.0], [5.0, 5.0, 0.0], [0.0, 1.0, 0.0]);`
pub(crate) fn set_camera(world: &BddWorld, eye: Point3, target: Point3, up: Point3) {
    let point = |[x, y, z]: Point3| Point { x, y, z };
    let [x, y, z] = up;
    let camera = SetCameraArgs {
        eye: point(eye),
        target: point(target),
        up: Vector { x, y, z },
        fov: std::f64::consts::FRAC_PI_4,
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let set = client.view().set_camera(&camera);
    set.unwrap_or_else(|e| panic!("view.setCamera({camera:?}): {e}"));
}

/// Look from the front and a small distance above to the place `at`, 4.6 cm away. A needle of the
/// comb is a line in this view and not a point.
///
/// # Example
/// `look_from_front(world, [5.0, 0.0, 0.0]);`
pub(crate) fn look_from_front(world: &BddWorld, at: Point3) {
    let [x, y, z] = at;
    set_camera(world, [x, y - 4.5, z + 1.0], at, [0.0, 0.0, 1.0]);
}

/// Look down to the place `at` from `height` cm above it.
///
/// # Example
/// `look_down_from(world, 8.0, [5.0, 0.0, 0.0]);`
pub(crate) fn look_down_from(world: &BddWorld, height: f64, at: Point3) {
    let [x, y, z] = at;
    set_camera(world, [x, y, z + height], at, [0.0, 1.0, 0.0]);
}

/// Look up to the place `at`, thus the lower one of two surfaces is in front.
pub(super) fn look_from_below(world: &BddWorld, at: Point3) {
    let [x, y, z] = at;
    set_camera(world, [x, y, z - 40.0], at, [0.0, 1.0, 0.0]);
}

/// Whether the view shows a needle of the comb between the place `at` and the place `to`, in an area
/// with the `height` in pixels.
fn has_needle(world: &mut BddWorld, ([at, to], height): ([Point3; 2], i16)) -> bool {
    let [start, end] = [at, to].map(|place| pixel_of(world, place));
    let width = (end[0] - start[0]).max(1);
    locator_colors_in(world, [start[0], start[1] - height / 2, width, height]) > 0
}

/// The view shows the comb between two places, or it shows no needle there.
pub(super) fn assert_comb(world: &mut BddWorld, between: ([Point3; 2], i16), is_shown: bool) {
    let is_correct = (0..TRIES).any(|_| {
        std::thread::sleep(Duration::from_millis(200));
        has_needle(world, between) == is_shown
    });
    assert!(
        is_correct,
        "comb at {between:?}: expected shown = {is_shown}"
    );
}

/// Number of pictures in which the comb can come or go.
const TRIES: usize = 15;
