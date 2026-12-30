// SPDX-License-Identifier: GPL-2.0-only
//! Move with the pointer on one point of the first spline of the sketch (#4430).

use super::{
    super::{
        dimensions_group::annotation,
        pick::{self, Target},
        shared::open_ribbon_tool,
    },
    common, spline_draw, spline_history,
};
use crate::{steps::expect, world::BddWorld};

/// The place in the scenario state for the pixel of the base point.
const BASE_PIXEL: &str = "move_base_pixel";

/// The place, in centimeters, of the point number `index` of the spline.
fn point_cm(world: &BddWorld, index: usize) -> [f64; 2] {
    spline_draw::spline_points_cm(world)[index]
}

/// Keep the spline as it is, and open Move from the ribbon.
///
/// # Example
/// `spline_move::open(world); spline_move::click_point(world, 1)`
pub(super) fn open(world: &mut BddWorld) {
    annotation::note_shape(world);
    spline_history::note(world);
    open_ribbon_tool(world, "Modify", "Move");
    expect::panel_open(world, &["Move"], true);
}

/// Click the point number `index` of the spline.
///
/// # Example
/// `spline_move::click_point(world, 1)`
pub(super) fn click_point(world: &mut BddWorld, index: usize) {
    let at = point_cm(world, index);
    pick::click(world, Target::At(at));
}

/// Take the point, not the curve, from the list of the items at the last click.
///
/// # Example
/// `spline_move::choose_point(world)`
pub(super) fn choose_point(world: &mut BddWorld) {
    pick::chooser_open(world);
    pick::choose_candidate(world, "Point", 0);
    pick::chooser_closed(world);
}

/// Click a base point that is `offset` pixels from the point number `index`.
///
/// # Example
/// `spline_move::choose_base(world, 1, [41, 99])`
pub(super) fn choose_base(world: &mut BddWorld, index: usize, offset: [i16; 2]) {
    common::click_ui(world, "Base Point");
    expect::status(world, &["Select base point"]);
    let point = pick::pixel_at(world, point_cm(world, index));
    let base = [0, 1].map(|axis| point[axis] + offset[axis]);
    let text = serde_json::to_string(&base).expect("pixel as JSON");
    world.sketch.kv.insert(BASE_PIXEL.into(), text);
    world.click_at(base).expect("click the base point");
}

/// Click the destination, `down` pixels below the base point, and see that the spline changes.
///
/// # Example
/// `spline_move::choose_destination(world, 80)`
pub(super) fn choose_destination(world: &mut BddWorld, down: i16) {
    expect::status(world, &["Select endpoint for Move"]);
    let base = &world.sketch.kv[BASE_PIXEL];
    let [x, y]: [i16; 2] = serde_json::from_str(base).expect("pixel as JSON");
    world
        .click_at([x, y + down])
        .expect("click the destination");
    annotation::shape_changed(world);
    spline_history::note(world);
}

/// The points of the spline before and after the movement in the pixels of the present view.
///
/// # Example
/// `let [before, after] = spline_move::before_and_after(world);`
pub(super) fn before_and_after(world: &BddWorld) -> [Vec<[i16; 2]>; 2] {
    let states = spline_history::states(world);
    let [.., before, after] = states.as_slice() else {
        panic!("spline: expected the states before and after Move, got {states:?}");
    };
    [before, after].map(|state| pick::pixels_at(world, state))
}

/// Each point of `indices` is lower on the screen than before the movement.
///
/// # Example
/// `spline_move::went_down(world, &[0, 1])`
pub(super) fn went_down(world: &BddWorld, indices: &[usize]) {
    let [before, after] = before_and_after(world);
    for index in indices {
        let (from, to) = (before[*index], after[*index]);
        assert!(
            to[1] > from[1],
            "point {index}: expected it below {from:?}, got {to:?}"
        );
    }
}
