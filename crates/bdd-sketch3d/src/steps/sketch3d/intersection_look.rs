// SPDX-License-Identifier: GPL-2.0-only
//! The picture of Intersection Curve before OK: the selected face and the selected plane (#4430).

use super::{
    constraint_ops::set_camera_view, equation_curve::body::pixel_of,
    shared_live::hover_viewport_offset,
};
use crate::{
    steps::{
        camera_view::Space,
        drawing::frame_probe::colors_at,
        shell::live_controls::eventually,
        sketch::pick::ink::{area_has_selection_color, selection_color},
    },
    world::BddWorld,
};

type Color = [u8; 3];

/// The view goes to the solid from the front, the right, and the top. The target is to the left of
/// the solid, because the panel covers that part of the window.
const TARGET: Space = [-3.0, 0.0, 2.6];
const EYE: Space = [9.0, 9.0, 16.6];
/// Half of the size of an area in pixels.
const REACH: i16 = 4;
/// The smallest change of a color, as the sum of its three parts. The background changes by less
/// than half of this from the top to the bottom of the view.
const SEEN: i32 = 12;
/// The solid goes from -12.5 to 12.5 mm in Y, and to 20 mm in Z.
const ON_FACE: Space = [0.0, 0.4, 2.0];
const FACE_EDGES: [Space; 2] = [[0.0, 1.25, 2.0], [0.0, -1.25, 2.0]];
/// A place that no plane covers in this view.
const BESIDE_PLANES: Space = [9.0, 0.0, -3.0];

/// The top and the bottom edge of the front face have the selection color. No other face has both.
/// Its surface has a mix of its own gray and that color.
///
/// # Example
/// `intersection_look::front_face_is_selected(world)`
pub(super) fn front_face_is_selected(world: &mut BddWorld) {
    look(world);
    for edge in FACE_EDGES {
        let area = area_at(world, edge);
        area_has_selection_color(world, area, true);
    }
    is_mixed(world, ON_FACE, gray_of);
}

/// The solid is gray, thus only the selection gives a hue to its face.
fn gray_of(color: Color) -> [i32; 3] {
    [color.map(i32::from).iter().sum::<i32>() / 3; 3]
}

/// The view has the color of the plane at each of these places beside the solid, in centimeters.
/// The background is still visible through it.
///
/// # Example
/// `intersection_look::plane_is_a_sheet(world, [[0.0, 2.6, 1.0], [0.0, -2.6, 1.0]])`
pub(super) fn plane_is_a_sheet(world: &mut BddWorld, places: [Space; 2]) {
    look(world);
    let area = area_at(world, BESIDE_PLANES);
    let background = colors_at(world, area)[0].map(i32::from);
    for place in places {
        is_mixed(world, place, |_| background);
    }
}

fn look(world: &mut BddWorld) {
    set_camera_view(world, EYE, TARGET, "intersection-look");
    hover_viewport_offset(world, 200, 220);
}

fn area_at(world: &BddWorld, at: Space) -> [i16; 4] {
    let [x, y] = pixel_of(world, at);
    [x - REACH, y - REACH, 2 * REACH + 1, 2 * REACH + 1]
}

/// Each color at `place` goes a visible part of the way from its `own` one to the selection color, and not
/// all of it.
fn is_mixed(world: &mut BddWorld, place: Space, own: impl Fn(Color) -> [i32; 3]) {
    let (area, wanted) = (area_at(world, place), selection_color(world));
    eventually("a translucent selection color", || {
        let seen = colors_at(world, area);
        let is_mix =
            |color: &Color| *color != wanted && change(own(*color), *color, wanted) >= SEEN;
        let message =
            || format!("{place:?}, {area:?}: expected a part of {wanted:?}, got {seen:?}");
        seen.iter().all(is_mix).then_some(()).ok_or_else(message)
    });
}

/// How far `color` is from `own` in the direction of `wanted`, as the sum of the three parts.
fn change(own: [i32; 3], color: Color, wanted: Color) -> i32 {
    let part = |at: usize| {
        let way = (i32::from(wanted[at]) - own[at]).signum();
        (i32::from(color[at]) - own[at]) * way
    };
    (0..3).map(part).sum()
}

#[cfg(test)]
mod tests {
    use super::change;

    #[test]
    fn only_a_change_to_the_selection_color_counts() {
        let (own, teal) = ([26, 29, 36], [45, 212, 191]);
        assert_eq!(change(own, [26, 29, 36], teal), 0);
        assert_eq!(change(own, [26, 83, 76], teal), 94);
        assert!(change(own, [26, 10, 20], teal) < 0);
    }
}
