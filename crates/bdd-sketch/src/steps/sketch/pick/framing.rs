// SPDX-License-Identifier: GPL-2.0-only
//! A view at right angles to the open sketch, as a user has after "Edit Sketch" (#4430).

use super::super::shared_asserts::active_sketch_entities;
use crate::world::BddWorld;
pub(crate) use oblikovati_bdd_core::steps::sketch::pick::framing::{
    SKETCH_PIXELS, extent, look_at, look_at_area, look_at_sketch,
};

/// The part of the usual distance for a look at the curves: a menu of the window must not cover a
/// complete curve.
const CLOSE: f64 = 0.65;
/// The part of the sketch size that the view goes down, for a menu below the sketch.
const MENU_ROOM: f64 = 0.4;
/// The part of the usual size for a look at a line below a menu.
const MENU_ZOOM: f64 = 0.8;

/// Look at the open sketch with its geometry in the upper part of the view. The menu of a click then
/// opens below the item, and does not cover it.
///
/// # Example
/// `pick::look_above_menu(world)`
pub(in crate::steps::sketch) fn look_above_menu(world: &BddWorld) {
    if let Some(([x, y], size)) = extent(&active_sketch_entities(world)) {
        // The menu is wider than the sketch in the usual view.
        let size = size * MENU_ZOOM;
        look_at(world, ([x, y - size * MENU_ROOM], size));
    }
}

/// Look at the curves of the open sketch, without the points that no curve uses. The points of a
/// fixture can be far from the curves, and then each curve is only some pixels long.
///
/// # Example
/// `pick::look_at_curves(world)`
pub(in crate::steps::sketch) fn look_at_curves(world: &BddWorld) {
    let mut rows = active_sketch_entities(world);
    rows.retain(|row| row.kind != "point");
    if let Some((middle, size)) = extent(&rows) {
        look_at(world, (middle, size * CLOSE));
    }
}

/// Look at right angles at `middle`, in centimeters, with `pixels` for each millimeter.
///
/// # Example
/// `pick::look_at_scale(world, [0.0, 0.0], 200.0)`
pub(in crate::steps::sketch) fn look_at_scale(world: &BddWorld, middle: [f64; 2], pixels: f64) {
    look_at(world, (middle, SKETCH_PIXELS / (pixels * 10.0)));
}

/// The place on the sketch plane, in centimeters, that is `to_right` millimeters to the right and
/// `up` millimeters above the sketch origin in the view. The sketch axes must be along the screen.
///
/// # Example
/// `pick::from_view(world, [-4.0, -6.0])`
pub(in crate::steps::sketch) fn from_view(world: &BddWorld, [to_right, up]: [f64; 2]) -> [f64; 2] {
    let (_, view) = super::screen_sketch(world);
    let pixel = |at| view.pixel(at).expect("the sketch origin in the view");
    let origin = pixel([0.0, 0.0]);
    [[1.0, 0.0], [0.0, 1.0]].map(|axis| {
        let [x, y] = pixel(axis);
        let (right, above) = (x - origin[0], origin[1] - y);
        let millimeters = match right.abs() > above.abs() {
            true => to_right * right.signum(),
            false => up * above.signum(),
        };
        millimeters / 10.0
    })
}

/// The distance `along` in the sketch, in centimeters, as millimeters to the right and up in the
/// view.
///
/// # Example
/// `to_view(world, [1.0, 0.0])`
pub(in crate::steps::sketch) fn to_view(world: &BddWorld, along: [f64; 2]) -> [f64; 2] {
    let (_, view) = super::screen_sketch(world);
    let pixel = |at| view.pixel(at).expect("the sketch origin in the view");
    let origin = pixel([0.0, 0.0]);
    let axes = [[1.0, 0.0], [0.0, 1.0]].map(|axis| {
        let [x, y] = pixel(axis);
        let (right, up) = (x - origin[0], origin[1] - y);
        let pixels = right.hypot(up);
        [right / pixels, up / pixels]
    });
    std::array::from_fn(|i| (axes[0][i] * along[0] + axes[1][i] * along[1]) * 10.0)
}
