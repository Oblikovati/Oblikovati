// SPDX-License-Identifier: GPL-2.0-only
//! The colors of a helical curve and of its dotted axis in the picture of the window (#4430).

use super::selection::{helix_key_points, set_helix_camera};
use crate::{
    steps::{
        camera_view::Space,
        drawing::frame_probe::{colors_at, contrasts},
        sketch::pick::ink::area_has_selection_color,
        sketch3d::{
            curve_look::{CYAN, area_has},
            equation_curve::body,
        },
    },
    world::BddWorld,
};

/// Places along the helix and along its axis, away from the ends and from the clicked middle.
const PARTS: [f64; 8] = [0.12, 0.2, 0.3, 0.4, 0.6, 0.7, 0.8, 0.88];

/// Places along the axis. The helix crosses it at 0.25 and at 0.75 in the view of the steps.
const AXIS_PARTS: [f64; 6] = [0.12, 0.35, 0.42, 0.58, 0.65, 0.88];
/// The text of the diameter annotation of the helix with a radius of 5 mm.
const DIAMETER: &str = "\u{2300}10";
/// Half of the size of an area with a dot of the axis, in pixels.
const DOT: i16 = 6;
/// The distance of the camera, and of the helix from the middle of the view, in axis lengths.
const AWAY: f64 = 5.4;
const BESIDE: f64 = 2.45;

/// Each visible place of the helix has the color of the selection (`chosen` = true), or none has it.
///
/// # Example
/// `look::helix_has_selection_color(world, true)`
pub(super) fn helix_has_selection_color(world: &mut BddWorld, chosen: bool) {
    let places = PARTS.map(|part| on_helix(beside_menu(world), part));
    body::curve_has_selection_color(world, &places, chosen);
}

/// Each visible place of the helix is green, because the pointer is on it.
///
/// # Example
/// `look::helix_is_green(world)`
pub(super) fn helix_is_green(world: &mut BddWorld) {
    let (from, to, start) = helix_key_points(world);
    let places = PARTS.map(|part| on_helix([from, to, start], part));
    body::curve_is_green(world, &places);
}

/// Each part of the dotted axis has the color of the selection (`chosen` = true), or none has it.
///
/// # Example
/// `look::axis_has_selection_color(world, true)`
pub(super) fn axis_has_selection_color(world: &mut BddWorld, chosen: bool) {
    let [from, to, _] = beside_menu(world);
    let places = AXIS_PARTS.map(|part| between(from, to, part));
    for [x, y] in body::free_pixels(world, &places) {
        // An area is larger than a gap between two dots.
        let area = [x - DOT, y - DOT, 2 * DOT + 1, 2 * DOT + 1];
        area_has_selection_color(world, area, chosen);
    }
}

/// Each free part of the dotted axis is there in its usual color.
///
/// # Example
/// `look::axis_is_shown(world)`
pub(super) fn axis_is_shown(world: &mut BddWorld) {
    let [from, to, _] = beside_menu(world);
    let places = AXIS_PARTS.map(|part| between(from, to, part));
    for at in body::free_pixels(world, &places) {
        area_has(world, at, DOT, CYAN);
    }
}

/// The text of the diameter has the color of the selection, or it has none of it.
///
/// # Example
/// `look::diameter_has_selection_color(world, true)`
pub(super) fn diameter_has_selection_color(world: &mut BddWorld, chosen: bool) {
    let area = diameter_text(world);
    area_has_selection_color(world, area, chosen);
}

/// The text of the diameter is in the view, and its pixels are different from its background.
///
/// # Example
/// `look::diameter_is_shown(world)`
pub(super) fn diameter_is_shown(world: &mut BddWorld) {
    let area = diameter_text(world);
    let colors = colors_at(world, area);
    let has_ink = colors.iter().any(|color| contrasts(*color, colors[0]));
    assert!(
        has_ink,
        "diameter {area:?}: expected a text, got {colors:?}"
    );
}

/// The box of the text beside the menu: left, top, width, height.
fn diameter_text(world: &mut BddWorld) -> [i16; 4] {
    beside_menu(world);
    let text = world.find_widget(DIAMETER);
    let text = text.unwrap_or_else(|e| panic!("the annotation {DIAMETER:?}: {e}"));
    text.bounds.expect("the box of the annotation")
}

/// Look at the side of the helix, and put it to the right of the menu, which opens at the middle.
/// The result is the start and the end of the axis, and the start of the helix.
fn beside_menu(world: &mut BddWorld) -> [Space; 3] {
    let (from, to, start) = helix_key_points(world);
    let along = [0, 1, 2].map(|at| to[at] - from[at]);
    let out = unit([0, 1, 2].map(|at| start[at] - from[at]));
    let size = along.iter().map(|it| it * it).sum::<f64>().sqrt();
    let (right, middle) = (unit(along), between(from, to, 0.5));
    let toward = cross(right, out);
    let target = [0, 1, 2].map(|at| middle[at] - right[at] * size * BESIDE);
    let eye = [0, 1, 2].map(|at| target[at] + toward[at] * size * AWAY);
    set_helix_camera(world, eye, target, out, "helix-beside-menu");
    [from, to, start]
}

fn unit(vector: Space) -> Space {
    let length = vector.iter().map(|it| it * it).sum::<f64>().sqrt();
    vector.map(|it| it / length)
}

fn cross(a: Space, b: Space) -> Space {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn between(from: Space, to: Space, part: f64) -> Space {
    [0, 1, 2].map(|at| from[at] + (to[at] - from[at]) * part)
}

/// A place on a helix with one counterclockwise turn, which the scenarios use: the start goes
/// around the axis while it goes along it.
fn on_helix([from, to, start]: [Space; 3], part: f64) -> Space {
    let along = [0, 1, 2].map(|at| to[at] - from[at]);
    let out = [0, 1, 2].map(|at| start[at] - from[at]);
    let side = cross(unit(along), out);
    let (sin, cos) = (std::f64::consts::TAU * part).sin_cos();
    [0, 1, 2].map(|at| from[at] + along[at] * part + out[at] * cos + side[at] * sin)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quarter_of_the_helix_is_a_quarter_turn_and_a_quarter_of_the_height() {
        let shape = [[1.0, 0.0, 0.0], [1.0, 0.0, 4.0], [1.5, 0.0, 0.0]];
        let near = |got: Space, want: Space| (0..3).all(|at| (got[at] - want[at]).abs() < 1.0e-9); // tol:test
        assert!(near(on_helix(shape, 0.0), [1.5, 0.0, 0.0]));
        assert!(near(on_helix(shape, 0.25), [1.0, 0.5, 1.0]));
        assert!(near(on_helix(shape, 1.0), [1.5, 0.0, 4.0]));
    }
}
