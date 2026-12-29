// SPDX-License-Identifier: GPL-2.0-only
//! Drags from the end of a curve with the active spline tool (#4430). Each place is in pixels from that
//! end, as the scenarios record it.

use super::super::{
    pick,
    shared_asserts::{active_sketch_entities, entity_points_cm},
};
use crate::{steps::expect, world::BddWorld};

type Place = [f64; 2];

/// The place in the scenario state for the pixel of the end.
const ORIGIN: &str = "spline_drag_origin";
const DRAG_STEPS: usize = 10;

/// Drag from the place `end`, in centimeters, by `offset` pixels, and keep its pixel.
///
/// # Example
/// `spline_end_drag::drag(world, right_end(world), [60, -38])`
pub(super) fn drag(world: &mut BddWorld, end: Place, offset: [i16; 2]) {
    let from = pick::pixel_at(world, end);
    let text = serde_json::to_string(&from).expect("pixel as JSON");
    world.sketch.kv.insert(ORIGIN.into(), text);
    let to = [0, 1].map(|axis| from[axis] + offset[axis]);
    world
        .drag_between(from, to, DRAG_STEPS)
        .expect("drag from the end");
}

/// Click the place that is `offset` pixels from the end of the last drag.
///
/// # Example
/// `spline_end_drag::click(world, [50, 62])`
pub(super) fn click(world: &mut BddWorld, offset: [i16; 2]) {
    let origin = &world.sketch.kv[ORIGIN];
    let origin: [i16; 2] = serde_json::from_str(origin).expect("pixel as JSON");
    let at = [0, 1].map(|axis| origin[axis] + offset[axis]);
    world.click_at(at).expect("click the fit point");
}

/// The active tool has one or more fit points and asks for the next one.
///
/// # Example
/// `spline_end_drag::asks_for_next_point(world)`
pub(super) fn asks_for_next_point(world: &BddWorld) {
    expect::status(world, &["Specify the next spline point"]);
}

/// The end of the first spline that is at the right on the screen.
///
/// # Example
/// `spline_end_drag::right_end(world)`
pub(super) fn right_end(world: &BddWorld) -> Place {
    let points = super::spline_draw::spline_points_cm(world);
    let ends = [points[0], points[points.len() - 1]];
    let pixels = pick::pixels_at(world, &ends);
    ends[usize::from(pixels[1][0] > pixels[0][0])]
}

/// The lower end of the line that is not level on the screen.
///
/// # Example
/// `spline_end_drag::lower_end_of_slope(world)`
pub(super) fn lower_end_of_slope(world: &BddWorld) -> Place {
    let rows = active_sketch_entities(world).into_iter();
    let lines = rows.filter(|row| row.kind == "line");
    let mut ends = lines.map(|row| entity_points_cm(&row)).map(|points| {
        let pixels = pick::pixels_at(world, &points);
        (points, pixels)
    });
    let slope =
        ends.find(|(_, pixels)| pixels[0][0] != pixels[1][0] && pixels[0][1] != pixels[1][1]);
    let (points, pixels) = slope.expect("a sloping line in the sketch");
    points[usize::from(pixels[1][1] > pixels[0][1])]
}
