// SPDX-License-Identifier: GPL-2.0-only
//! Checks a model that a vertical plane clips, in a view from the top. The two halves of the box are
//! at the two sides of the plane, thus the picture tells which half the view draws.

use super::{
    audit::{
        drawn_panels::{click_place, look_down_at, pixel_of},
        saved_planes::create_plane,
    },
    geometry_probe::Point3,
    shared::{click_ui_widget, start_named_tool},
    surfaces_ext::faces::add_box,
};
use crate::{
    steps::drawing::frame_probe::{colors_at, pictures_at},
    world::BddWorld,
};

const CLIPPED: &str = "ClippedBox";
/// Middle in cm of the top of the box. The plane goes through it, normal to X.
const MIDDLE: Point3 = [5.0, 5.0, 10.0];
/// Middles in cm of the two halves of the top of the box.
const HALVES: [Point3; 2] = [[2.5, 5.0, 10.0], [7.5, 5.0, 10.0]];
/// A place in cm beside the box.
const BESIDE: Point3 = [-3.0, 5.0, 10.0];
/// Smallest difference of a colour channel between the box and the background.
const CONTRAST: u8 = 12;

/// Add a closed box, and a plane that cuts it into two halves.
///
/// # Example
/// `add_sectioned_box(world);`
pub(crate) fn add_sectioned_box(world: &mut BddWorld) {
    add_box(world, CLIPPED, [[0.0; 3], [10.0; 3]]);
    create_plane(
        world,
        [5.0, 0.0, 0.0],
        [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        true,
    );
    look_down_at(world, MIDDLE);
}

/// Start Visual Clip, and turn it on in its panel.
///
/// # Example
/// `clip(world);`
pub(crate) fn clip(world: &mut BddWorld) {
    start_named_tool(world, "Visual Clip");
    click_ui_widget(world, "Visual Clip");
}

fn differs(a: [u8; 3], b: [u8; 3]) -> bool {
    a.iter().zip(b).any(|(a, b)| a.abs_diff(b) >= CONTRAST)
}

/// For each half of the box: the view draws it.
fn drawn_halves(world: &mut BddWorld) -> [bool; 2] {
    let places = [HALVES[0], HALVES[1], BESIDE].map(|at| {
        let [x, y] = pixel_of(world, at);
        [x - 4, y - 4, 8, 8]
    });
    let colours = pictures_at(world, &places, 1);
    [0, 1].map(|half| differs(colours[half][0], colours[2][0]))
}

/// The half of the box that the view does not draw. The view must draw the other half.
fn hidden_half(world: &mut BddWorld) -> Point3 {
    match drawn_halves(world) {
        [true, false] => HALVES[1],
        [false, true] => HALVES[0],
        both => panic!("expected one drawn half of the box, got drawn = {both:?}"),
    }
}

/// The view draws one half of the box, and a line along the plane in another colour.
///
/// # Example
/// `assert_half_drawn(world);`
pub(crate) fn assert_half_drawn(world: &mut BddWorld) {
    let hidden = hidden_half(world);
    let [middle, side] = [MIDDLE, hidden].map(|at| pixel_of(world, at));
    let background = colors_at(world, [side[0], side[1], 4, 4]);
    let across = colors_at(world, [middle[0] - 3, middle[1], 6, 1]);
    let half = colors_at(world, [2 * middle[0] - side[0], side[1], 4, 4]);
    let is_line = |colour: &&[u8; 3]| {
        let near = background.iter().chain(&half);
        near.copied().all(|other| differs(**colour, other))
    };
    assert!(
        across.iter().any(|colour| is_line(&colour)),
        "expected a section line at the plane, got the colours {across:?}"
    );
}

/// Click the half of the box that the view does not draw.
///
/// # Example
/// `click_hidden_half(world);`
pub(crate) fn click_hidden_half(world: &mut BddWorld) {
    let hidden = hidden_half(world);
    click_place(world, hidden);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_difference_is_the_same_colour() {
        assert!(!differs([40, 40, 44], [45, 41, 44]));
        assert!(differs([40, 40, 44], [40, 70, 44]));
    }
}
