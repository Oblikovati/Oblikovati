// SPDX-License-Identifier: GPL-2.0-only
//! The colors that the view shows around the sketch (#4430).

use super::{
    pick,
    shared_asserts::{active_sketch_entities, entity_points_cm},
};
use crate::{
    steps::drawing::frame_probe::{colors_at, pictures_at},
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

const PICTURE_TIME: Duration = Duration::from_secs(3);
/// How much a channel of an equal color can be different, because the edge of a line is mixed with
/// the background.
const NEAR: u8 = 30;

/// Color probes on each side of a picture.
const PROBES: usize = 9;
/// A fill changes the blue channel at least by this value.
const FILL_BLUE: f64 = 8.0;

pub(super) type Color = [u8; 3];
pub(super) const RED: Color = [255, 0, 0];
pub(super) const YELLOW: Color = [255, 255, 0];
/// The color of a usual curve in the dark theme.
pub(super) const PURPLE: Color = [155, 140, 255];
pub(super) const CYAN: Color = [0, 255, 255];
pub(super) const GREEN: Color = [0, 255, 0];
pub(super) const BLUE: Color = [0, 0, 255];
pub(super) const WHITE: Color = [255, 255, 255];
/// The custom color of the scenarios for geometry properties.
pub(super) const CUSTOM: Color = [12, 234, 56];

pub(super) fn is_near(found: Color, wanted: Color) -> bool {
    let mut parts = found.iter().zip(wanted);
    parts.all(|(found, wanted)| found.abs_diff(wanted) <= NEAR)
}

/// The middle of the window, without the panels and the ribbon.
pub(super) fn middle(world: &BddWorld) -> [i16; 4] {
    let bounds = world.window_bounds().expect("bounds of the window");
    let [left, top, width, height] = bounds;
    [
        left + width * 3 / 10,
        top + height / 4,
        width * 4 / 10,
        height / 2,
    ]
}

/// The area of the sketch shows lines or areas of `color`, or it shows none.
///
/// # Example
/// `view_colors::shows(world, view_colors::YELLOW, true)`
pub(super) fn shows(world: &mut BddWorld, color: Color, shown: bool) {
    let place = middle(world);
    area_shows(world, place, color, shown);
}

/// The part `place` of the window shows `color`, or it does not show it.
///
/// # Example
/// `view_colors::area_shows(world, [400, 300, 5, 5], view_colors::RED, false)`
pub(super) fn area_shows(world: &mut BddWorld, place: [i16; 4], color: Color, shown: bool) {
    let settled = wait_for(PICTURE_TIME, || {
        let colors = colors_at(world, place);
        let has_it = colors.iter().any(|seen| is_near(*seen, color));
        (has_it == shown).then_some(())
    });
    assert!(
        settled.is_some(),
        "view: expected the color {color:?} = {shown}"
    );
}

/// The place `inside` is more blue than the background at `beside`: the region has a fill.
///
/// # Example
/// `view_colors::is_filled(world, [0.0, 0.0], [9.0, 0.0])`
pub(super) fn is_filled(world: &mut BddWorld, inside: [f64; 2], beside: [f64; 2]) {
    has_fill(world, [inside, beside], true);
}

/// The place `inside` has the color of the background at `beside`.
///
/// # Example
/// `view_colors::is_not_filled(world, [0.0, 0.0], [9.0, 0.0])`
pub(super) fn is_not_filled(world: &mut BddWorld, inside: [f64; 2], beside: [f64; 2]) {
    has_fill(world, [inside, beside], false);
}

/// The region inside all lines of the sketch has the fill of a selection, or it has none.
///
/// # Example
/// `view_colors::region_is_shaded(world, false)`
pub(super) fn region_is_shaded(world: &mut BddWorld, shaded: bool) {
    let rows = active_sketch_entities(world);
    let lines = rows.iter().filter(|row| row.kind == "line");
    let points: Vec<[f64; 2]> = lines.flat_map(entity_points_cm).collect();
    let ends = |axis: usize| {
        let places = points.iter().map(|at| at[axis]);
        places.fold([f64::MAX, f64::MIN], |[low, high], at| {
            [low.min(at), high.max(at)]
        })
    };
    let [x, y] = [ends(0), ends(1)];
    assert!(x[0] < x[1] && y[0] < y[1], "sketch: expected a rectangle");
    // A curve or a point can be in the middle, thus the place is away from it.
    let at = |part: f64| [x[0] + (x[1] - x[0]) * part, y[0] + (y[1] - y[0]) * 0.37];
    has_fill(world, [at(0.41), at(-0.1)], shaded);
}

fn has_fill(world: &mut BddWorld, places: [[f64; 2]; 2], filled: bool) {
    let areas = pick::pixels_at(world, &places).into_iter();
    let areas: Vec<[i16; 4]> = areas.map(|[x, y]| [x - 4, y - 4, 9, 9]).collect();
    let mut blue = [0.0; 2];
    let settled = wait_for(PICTURE_TIME, || {
        let pictures = pictures_at(world, &areas, PROBES);
        blue = [0, 1].map(|index| mean_blue(&pictures[index]));
        ((blue[0] - blue[1] >= FILL_BLUE) == filled).then_some(())
    });
    assert!(
        settled.is_some(),
        "fill of the region: expected {filled}, got the blue parts {blue:?} inside and beside it"
    );
}

/// The mean of the blue channel above the red one.
fn mean_blue(colors: &[Color]) -> f64 {
    let above = colors
        .iter()
        .map(|color| f64::from(color[2]) - f64::from(color[0]));
    above.sum::<f64>() / colors.len() as f64
}

#[cfg(test)]
mod tests {
    use super::{RED, YELLOW, is_near, mean_blue};

    #[test]
    fn a_blue_fill_is_above_a_gray_background() {
        assert!(mean_blue(&[[20, 40, 90]]) > mean_blue(&[[28, 30, 36]]) + 8.0);
    }

    #[test]
    fn the_edge_of_a_line_has_nearly_its_color() {
        assert!(is_near([230, 20, 10], RED));
        assert!(!is_near([230, 200, 10], RED));
        assert!(is_near([240, 235, 20], YELLOW));
    }
}
