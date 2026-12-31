// SPDX-License-Identifier: GPL-2.0-only
//! The picture of Curve on Face: the clicked points, the curve through them before the command
//! makes it, and the finished curve on its face (#4430).

use super::{
    arc::live::entities,
    constraint_ops::set_camera_view,
    curve_look::{CYAN, PURPLE, area_has},
    shared_live::{hover_viewport_offset, viewport_offset},
};
use crate::{
    steps::{camera_view::Space, sketch::pick::ink::parse_color},
    world::BddWorld,
};
use oblikovati_api::types::{SKETCH3_D_ENTITY_ON_FACE, TOKEN_SKETCH_PREVIEW};

/// Half of the size of the area with the mark of a point, in pixels.
const MARK: i16 = 3;
/// Half of the size of the area with the middle of a part of the curve. It is smaller than the
/// distance to the marks, and larger than the distance between the curve and a straight line.
const PART: i16 = 5;
/// The camera is so near to the finished curve that a straight line would be outside the area.
const NEAR_CM: f64 = 1.5;

/// Each of these places, in pixels from the middle of the window, has a cyan mark.
///
/// # Example
/// `curve_on_face_look::points_are_marked(world, &[[0, 0], [-24, 6]])`
pub(super) fn points_are_marked(world: &mut BddWorld, places: &[[i16; 2]]) {
    for [x, y] in places {
        let at = viewport_offset(world, *x, *y);
        area_has(world, at, MARK, CYAN);
    }
}

/// The preview goes from each of these places to the next one, in pixels from the middle.
///
/// # Example
/// `curve_on_face_look::preview_connects(world, &[[0, 0], [-24, 6]])`
pub(super) fn preview_connects(world: &mut BddWorld, places: &[[i16; 2]]) {
    let color = preview_color(world);
    for pair in places.windows(2) {
        let [x, y] = [0, 1].map(|axis| (pair[0][axis] + pair[1][axis]) / 2);
        let at = viewport_offset(world, x, y);
        area_has(world, at, PART, color);
    }
}

/// The color of the theme for a curve that a command did not make yet.
///
/// # Example
/// `curve_on_face_look::preview_color(world)`
pub(super) fn preview_color(world: &BddWorld) -> [u8; 3] {
    let theme = world.client().expect("wire client").theme().active();
    let colors = theme.expect("theme.active").colors.unwrap_or_default();
    let text = colors.get(TOKEN_SKETCH_PREVIEW.0.as_ref());
    let color = text.and_then(|text| parse_color(text));
    color.unwrap_or_else(|| panic!("preview color: expected \"#RRGGBB\", got {text:?}"))
}

/// The first Curve on Face is a smooth curve in the usual color, on the face of the solid.
///
/// # Example
/// `curve_on_face_look::curve_is_drawn(world)`
pub(super) fn curve_is_drawn(world: &mut BddWorld) {
    let [x, y, z] = middle_of_part(&fit_points(world));
    set_camera_view(world, [x, y, z + NEAR_CM], [x, y, z], "curve-on-face-look");
    // The item below the pointer is green.
    hover_viewport_offset(world, 200, 220);
    let middle = viewport_offset(world, 0, 0);
    area_has(world, middle, PART, PURPLE);
}

fn fit_points(world: &BddWorld) -> Vec<Space> {
    let rows = entities(world);
    let kind = SKETCH3_D_ENTITY_ON_FACE.0.as_ref();
    let curve = rows.iter().find(|row| row.kind == kind);
    let curve = curve.unwrap_or_else(|| panic!("{kind}: expected it in {rows:?}"));
    let points = curve.points.iter().flatten().flatten();
    points
        .filter_map(|at| at.as_slice().try_into().ok())
        .collect()
}

/// The place on a Catmull-Rom curve in the middle between two fit points. The curve is not
/// straight there when the points before and after the part are not on its line.
fn middle_of_part(fits: &[Space]) -> Space {
    let first = (fits.len().saturating_sub(1)) / 2;
    let [Some(from), Some(to)] = [first, first + 1].map(|index| fits.get(index).copied()) else {
        panic!("curve on face: expected two or more points, got {fits:?}");
    };
    // An end of the curve has the direction of its chord.
    let beyond = |end: Space, inner: Space| [0, 1, 2].map(|axis| 2.0 * end[axis] - inner[axis]);
    let before = first.checked_sub(1).and_then(|index| fits.get(index));
    let before = before.copied().unwrap_or_else(|| beyond(from, to));
    let after = fits.get(first + 2).copied();
    let after = after.unwrap_or_else(|| beyond(to, from));
    [0, 1, 2].map(|axis| (9.0 * (from[axis] + to[axis]) - before[axis] - after[axis]) / 16.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_middle_of_a_part_is_outside_the_chord_when_the_curve_turns() {
        let line = [[0.0; 3], [2.0, 0.0, 0.0]];
        assert_eq!(middle_of_part(&line), [1.0, 0.0, 0.0]);
        let turn = [
            [0.0, -1.0, 0.0],
            [0.0; 3],
            [2.0, 0.0, 0.0],
            [2.0, -1.0, 0.0],
        ];
        assert_eq!(middle_of_part(&turn), [1.0, 0.125, 0.0]);
    }
}
