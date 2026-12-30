// SPDX-License-Identifier: GPL-2.0-only
//! The colors of a spatial equation curve in the picture of the window (#4430).

use crate::{
    steps::{
        camera_view::{ScreenCamera, Space},
        sketch::{menu_covers, pixel_has_selection_color, pixel_is_green},
        sketch3d::arc::live::entities,
    },
    world::BddWorld,
};
use oblikovati_api::types::SKETCH3_D_ENTITY_EQUATION_CURVE;

/// Places along the curve, away from its end points and from its middle, where the steps click.
const BODY_PARTS: [f64; 6] = [0.1, 0.2, 0.3, 0.7, 0.8, 0.9];

/// Places along a line. A menu can cover most of a line, thus these go nearer to its ends. The
/// mark of a selected end point covers the outer places of the short equation curve.
const LINE_PARTS: [f64; 8] = [0.05, 0.1, 0.2, 0.3, 0.7, 0.8, 0.9, 0.95];

/// The two ends of the equation curve, in centimeters. The curve of the scenarios is straight.
///
/// # Example
/// `let [start, end] = body::ends(world);`
pub(super) fn ends(world: &BddWorld) -> [Space; 2] {
    let rows = entities(world);
    let kind = SKETCH3_D_ENTITY_EQUATION_CURVE.0.as_ref();
    let curve = rows.iter().find(|row| row.kind == kind);
    let curve = curve.unwrap_or_else(|| panic!("equation curve: expected it in {rows:?}"));
    let points = curve.points.iter().flatten().flatten();
    let places: Vec<Space> = points
        .filter_map(|at| at.as_slice().try_into().ok())
        .collect();
    let [start, .., end] = places.as_slice() else {
        panic!("equation curve: expected two ends, got {places:?}");
    };
    [*start, *end]
}

fn between([start, end]: [Space; 2], part: f64) -> Space {
    [0, 1, 2].map(|axis| start[axis] + (end[axis] - start[axis]) * part)
}

/// Each visible place of the curve has the color of the selection, or none has it. The menu and
/// the cue of a click can cover a part of the curve, but not all of it.
///
/// # Example
/// `body::has_selection_color(world, true)`
pub(super) fn has_selection_color(world: &mut BddWorld, chosen: bool) {
    let ends = ends(world);
    colors_fit(world, ends, &BODY_PARTS, chosen);
}

fn colors_fit(world: &mut BddWorld, line: [Space; 2], parts: &[f64], chosen: bool) {
    for at in free_places(world, line, parts) {
        pixel_has_selection_color(world, at, chosen);
    }
}

/// The places of the line that no menu and no cue covers.
fn free_places(world: &BddWorld, line: [Space; 2], parts: &[f64]) -> Vec<[i16; 2]> {
    let places = parts
        .iter()
        .map(|part| pixel_of(world, between(line, *part)));
    let places: Vec<[i16; 2]> = places.collect();
    let free = places.iter().copied().filter(|at| !menu_covers(world, *at));
    let free: Vec<[i16; 2]> = free.collect();
    assert!(
        !free.is_empty(),
        "curve: a menu or a cue covers all of {places:?}"
    );
    free
}

/// Each visible place of the line from `start` to `end`, in centimeters, has the color of the
/// selection (`chosen` = true), or none has it.
///
/// # Example
/// `body::line_has_selection_color(world, [[0.0; 3], [4.0, 0.0, 0.0]], true)`
pub(in crate::steps::sketch3d) fn line_has_selection_color(
    world: &mut BddWorld,
    line: [Space; 2],
    chosen: bool,
) {
    colors_fit(world, line, &LINE_PARTS, chosen);
}

/// Each visible place of the line from `start` to `end`, in centimeters, is green.
///
/// # Example
/// `body::line_is_green(world, [[0.0; 3], [4.0, 0.0, 0.0]])`
pub(in crate::steps::sketch3d) fn line_is_green(world: &mut BddWorld, line: [Space; 2]) {
    for at in free_places(world, line, &LINE_PARTS) {
        pixel_is_green(world, at);
    }
}

/// The pixel of a place in the model, in centimeters, for a click in the present view.
///
/// # Example
/// `pixel_of(world, [3.0, 2.0, 0.0])`
pub(in crate::steps::sketch3d) fn pixel_of(world: &BddWorld, at: Space) -> [i16; 2] {
    let window = world.window_bounds().expect("bounds of the window");
    let camera = world.client().expect("wire client").view().camera();
    let camera = ScreenCamera::new(&camera.expect("view.getCamera"), window);
    let pixel = camera.expect("a camera").pixel(at);
    let pixel = pixel.unwrap_or_else(|| panic!("{at:?}: expected it in front of the camera"));
    pixel.map(|value| value.round() as i16)
}

#[cfg(test)]
mod tests {
    use super::between;

    #[test]
    fn a_part_of_the_curve_is_between_its_ends() {
        let ends = [[0.0, 0.0, 0.0], [2.0, 0.0, 2.0]];
        assert_eq!(between(ends, 0.5), [1.0, 0.0, 1.0]);
        assert_eq!([between(ends, 0.0), between(ends, 1.0)], ends);
    }
}
