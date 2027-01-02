// SPDX-License-Identifier: GPL-2.0-only
//! The colors of a spatial equation curve in the picture of the window (#4430).

use crate::{
    a11y::A11yNode,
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

/// The free space around the buttons of a small toolbar, in pixels.
const TOOLBAR_BORDER: i16 = 12;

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
    let places: Vec<Space> = parts.iter().map(|part| between(line, *part)).collect();
    curve_has_selection_color(world, &places, chosen);
}

/// The pixels of the places that no menu, no cue, and no button of a small toolbar covers.
///
/// # Example
/// `body::free_pixels(world, &[[1.0, 0.0, 0.0]])`
pub(in crate::steps::sketch3d) fn free_pixels(world: &BddWorld, places: &[Space]) -> Vec<[i16; 2]> {
    let places = places.iter().map(|at| pixel_of(world, *at));
    let places: Vec<[i16; 2]> = places.collect();
    let nodes = world.query_widgets().expect("accessible widgets");
    let buttons = nodes.iter().filter(|node| is_toolbar_button(node));
    let buttons: Vec<[i16; 4]> = buttons.filter_map(|node| node.bounds).collect();
    let is_free = |at: &[i16; 2]| !menu_covers(world, *at) && !has_button(&buttons, *at);
    let free = places.iter().copied().filter(is_free);
    let free: Vec<[i16; 2]> = free.collect();
    assert!(
        !free.is_empty(),
        "curve: a menu or a cue covers all of {places:?}"
    );
    free
}

/// The mark of a relation is also a button, but it is small and lies beside its curve.
fn is_toolbar_button(node: &A11yNode) -> bool {
    node.role == "button" && !node.name.ends_with(" constraint")
}

/// One of the buttons, with the border of its toolbar, holds the pixel.
fn has_button(buttons: &[[i16; 4]], [x, y]: [i16; 2]) -> bool {
    let holds = |at: i16, from: i16, size: i16| {
        at >= from - TOOLBAR_BORDER && at <= from + size + TOOLBAR_BORDER
    };
    let mut buttons = buttons.iter();
    buttons.any(|[left, top, width, height]| holds(x, *left, *width) && holds(y, *top, *height))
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

/// Each visible one of the `places` on a curve, in centimeters, has the color of the selection
/// (`chosen` = true), or none has it.
///
/// # Example
/// `body::curve_has_selection_color(world, &[[1.0, 0.0, 0.0]], true)`
pub(in crate::steps::sketch3d) fn curve_has_selection_color(
    world: &mut BddWorld,
    places: &[Space],
    chosen: bool,
) {
    for at in free_pixels(world, places) {
        pixel_has_selection_color(world, at, chosen);
    }
}

/// Each visible place of the line from `start` to `end`, in centimeters, is green.
///
/// # Example
/// `body::line_is_green(world, [[0.0; 3], [4.0, 0.0, 0.0]])`
pub(in crate::steps::sketch3d) fn line_is_green(world: &mut BddWorld, line: [Space; 2]) {
    curve_is_green(world, &LINE_PARTS.map(|part| between(line, part)));
}

/// Each visible one of the `places` on a curve, in centimeters, is green.
///
/// # Example
/// `body::curve_is_green(world, &[[1.0, 0.0, 0.0]])`
pub(in crate::steps::sketch3d) fn curve_is_green(world: &mut BddWorld, places: &[Space]) {
    for at in free_pixels(world, places) {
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
    use super::{between, has_button};

    #[test]
    fn a_button_covers_its_place_and_the_border_of_its_toolbar() {
        let buttons = [[100, 50, 80, 20]];
        assert!(has_button(&buttons, [140, 60]) && has_button(&buttons, [90, 42]));
        assert!(!has_button(&buttons, [80, 60]) && !has_button(&buttons, [140, 90]));
    }

    #[test]
    fn a_part_of_the_curve_is_between_its_ends() {
        let ends = [[0.0, 0.0, 0.0], [2.0, 0.0, 2.0]];
        assert_eq!(between(ends, 0.5), [1.0, 0.0, 1.0]);
        assert_eq!([between(ends, 0.0), between(ends, 1.0)], ends);
    }
}
