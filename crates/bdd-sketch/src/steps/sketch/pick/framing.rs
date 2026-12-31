// SPDX-License-Identifier: GPL-2.0-only
//! A view at right angles to the open sketch, as a user has after "Edit Sketch" (#4430).

use super::super::{
    assertions::sketch_dimensions, shared::active_sketch_index,
    shared_asserts::active_sketch_entities,
};
use crate::world::BddWorld;
pub(crate) use oblikovati_bdd_core::steps::sketch::pick::framing::{
    SKETCH_PIXELS, extent, look_at, look_at_area, look_at_sketch,
};

/// The part of the usual distance for a look at the curves: a menu of the window must not cover a
/// complete curve.
const CLOSE: f64 = 0.65;
/// The part of the sketch size that the view goes down, for a menu below the sketch.
const MENU_ROOM: f64 = 0.4;
/// The length of a line in the view that is longer than the width of a menu.
const BESIDE_PIXELS: f64 = 620.0;
/// The part of the usual size for a look at a line below a menu.
const MENU_ZOOM: f64 = 0.8;
/// The zoom and the room for a menu on a free place.
const FAR_ZOOM: f64 = 1.2;
const FAR_ROOM: f64 = 0.33;
/// The zoom and the room for a sketch with a dimension, whose text is above the curves.
const WITH_DIMENSION: [f64; 2] = [MENU_ZOOM, 0.2];

/// Look at the open sketch with its geometry in the upper part of the view. The menu of a click then
/// opens below the item, and does not cover it.
///
/// # Example
/// `pick::look_above_menu(world)`
pub(in crate::steps::sketch) fn look_above_menu(world: &BddWorld) {
    if let Some(([x, y], size)) = extent(&active_sketch_entities(world)) {
        // The menu is wider than the sketch in the usual view.
        let dimensions = sketch_dimensions(world, active_sketch_index(world));
        let [zoom, room] = match dimensions.is_empty() {
            true => [MENU_ZOOM, MENU_ROOM],
            false => WITH_DIMENSION,
        };
        let size = size * zoom;
        look_at(world, ([x, y - size * room], size));
    }
}

/// Look at the open sketch from farther away, with its geometry in the upper part of the view. The
/// menu of a click below the sketch then covers none of it.
///
/// # Example
/// `pick::look_far_above_menu(world)`
pub(in crate::steps::sketch) fn look_far_above_menu(world: &BddWorld) {
    if let Some(([x, y], size)) = extent(&active_sketch_entities(world)) {
        let size = size * FAR_ZOOM;
        look_at(world, ([x, y - size * FAR_ROOM], size));
    }
}

/// Look at the open sketch so close that the ends of the line `from` to `to`, in centimeters, are
/// beside a menu that a click on its middle opens.
///
/// # Example
/// `pick::look_beside_menu(world, [[0.0, 0.0], [2.0, 0.0]])`
pub(in crate::steps::sketch) fn look_beside_menu(world: &BddWorld, [from, to]: [[f64; 2]; 2]) {
    let middle = [0, 1].map(|axis| (from[axis] + to[axis]) * 0.5);
    let length = (to[0] - from[0]).hypot(to[1] - from[1]);
    look_at(world, (middle, length * SKETCH_PIXELS / BESIDE_PIXELS));
}

/// Look at the open sketch `closer` times as near as usual: more of its curves are then beside a menu.
///
/// # Example
/// `pick::look_closer(world, 2.0)`
pub(in crate::steps::sketch) fn look_closer(world: &BddWorld, closer: f64) {
    if let Some((middle, size)) = extent(&active_sketch_entities(world)) {
        look_at(world, (middle, size / closer));
    }
}

/// Look at the curves of the open sketch, without the points that no curve uses. The points of a
/// fixture can be far from the curves, and then each curve is only some pixels long.
///
/// # Example
/// `pick::look_at_curves(world)`
pub(in crate::steps::sketch) fn look_at_curves(world: &BddWorld) {
    look_at_curves_by(world, CLOSE, [0.0; 2]);
}

/// As [`look_at_curves`], from `part` of the usual distance, and with the middle of the view moved
/// by `beside`, in parts of the size of the view.
///
/// # Example
/// `pick::look_at_curves_by(world, 0.5, [0.3, 0.0])`
pub(in crate::steps::sketch) fn look_at_curves_by(world: &BddWorld, part: f64, beside: [f64; 2]) {
    let mut rows = active_sketch_entities(world);
    rows.retain(|row| row.kind != "point");
    if let Some((middle, size)) = extent(&rows) {
        let size = size * part;
        let middle = [0, 1].map(|axis| middle[axis] + beside[axis] * size);
        look_at(world, (middle, size));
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
