// SPDX-License-Identifier: GPL-2.0-only
//! Drags from the end of a curve with the active spline tool (#4430). Each place is in pixels from that
//! end, as the scenarios record it.

use super::super::{
    format_text_group::curve_format::drawn_share,
    pick,
    shared_asserts::{active_sketch_entities, entity_points_cm},
};
use crate::{steps::expect, world::BddWorld};

type Place = [f64; 2];

/// The place in the scenario state for the pixel of the end.
const ORIGIN: &str = "spline_drag_origin";
const DRAG_STEPS: usize = 10;
/// The directions are read at this distance from the end, in pixels: the mark of the end is smaller.
const RING: f64 = 20.0;
/// The step from one direction to the next one, in degrees.
const TURN: usize = 5;
/// A line that is some pixels wide covers directions in this range, in degrees.
const STRAIGHT: usize = 20;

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

/// The curves and the handles leave the start of the last drag in directions that are not on one
/// straight line. The contract does not give the direction of a handle, thus this reads the view.
///
/// # Example
/// `spline_end_drag::has_corner(world)`
pub(super) fn has_corner(world: &mut BddWorld) {
    let origin = &world.sketch.kv[ORIGIN];
    let [x, y]: [i16; 2] = serde_json::from_str(origin).expect("pixel as JSON");
    pick::hover(world, pick::Target::Empty);
    let on_ring = |degrees: &usize| {
        let turn = (*degrees as f64).to_radians();
        let part = |origin: i16, along: f64| origin + (RING * along).round() as i16;
        [part(x, turn.cos()), part(y, turn.sin())]
    };
    let turns: Vec<usize> = (0..360).step_by(TURN).collect();
    let drawn = turns
        .into_iter()
        .filter(|degrees| drawn_share(world, &[on_ring(degrees)]) > 0.0);
    let drawn: Vec<usize> = drawn.collect();
    assert!(
        is_bent(&drawn),
        "join: expected directions that make a corner, got {drawn:?} degrees"
    );
}

/// Two of the directions are apart by more than a line is wide, when a line counts in both ways.
fn is_bent(degrees: &[usize]) -> bool {
    let apart = |a: usize, b: usize| {
        let turn = a.abs_diff(b) % 180;
        turn.min(180 - turn)
    };
    let mut pairs = degrees
        .iter()
        .flat_map(|a| degrees.iter().map(|b| (*a, *b)));
    pairs.any(|(a, b)| apart(a, b) > STRAIGHT)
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

#[cfg(test)]
mod tests {
    use super::is_bent;

    #[test]
    fn a_straight_join_has_no_corner() {
        assert!(!is_bent(&[355, 0, 5, 180, 185]));
        assert!(is_bent(&[0, 180, 225]));
        assert!(!is_bent(&[]));
    }
}
