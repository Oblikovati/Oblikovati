// SPDX-License-Identifier: GPL-2.0-only
//! Which geometry of the fixtures the Rotate steps select, as the user sees it in the view (#4430).

use super::super::{
    dimensions_group::line_tool,
    pick::{self, Target},
    shared_asserts::active_sketch_entities,
};
use super::{
    rotate_state::{self, Place},
    rotate_tool::{self, OPTIMIZE},
};
use crate::{steps::expect, world::BddWorld};

pub(super) const ORIGIN: Place = [0.0; 2];
/// A line with less than this part of its width as its height on the screen is level.
const LEVEL: f64 = 0.02;
/// A place on an ellipse between the ends of both axes, in radians.
const ON_ELLIPSE: f64 = 2.2;

/// A line on the screen: its left end, its right end, and its number in the sketch.
struct SeenLine {
    number: usize,
    ends: [Place; 2],
    pixels: [[i16; 2]; 2],
}

impl SeenLine {
    fn is_level(&self) -> bool {
        let [[left, a], [right, b]] = self.pixels.map(|pixel| pixel.map(f64::from));
        (a - b).abs() < LEVEL * (right - left)
    }
}

fn seen_lines(world: &BddWorld) -> Vec<SeenLine> {
    let rows = active_sketch_entities(world);
    let count = rows.iter().filter(|row| row.kind == "line").count();
    let seen = |number| {
        let mut ends = line_tool::ends(world, number);
        let mut pixels = pick::pixels_at(world, &ends);
        if pixels[0][0] > pixels[1][0] {
            ends.reverse();
            pixels.reverse();
        }
        SeenLine {
            number,
            ends,
            pixels: [pixels[0], pixels[1]],
        }
    };
    (0..count).map(seen).collect()
}

/// The highest of the level lines in the view.
fn upper_line(world: &BddWorld) -> SeenLine {
    let level = seen_lines(world).into_iter().filter(SeenLine::is_level);
    let highest = level.min_by_key(|line| line.pixels[0][1]);
    highest.expect("sketch: expected a level line in the view")
}

/// The first line that is not level.
fn diagonal(world: &BddWorld) -> SeenLine {
    let mut lines = seen_lines(world).into_iter();
    let found = lines.find(|line| !line.is_level());
    found.expect("sketch: expected a sloping line in the view")
}

fn lower_end(line: &SeenLine) -> Place {
    let [left, right] = line.pixels;
    line.ends[usize::from(right[1] > left[1])]
}

/// The angle of 45 degrees, up or down, that makes a level line rise to the right in the view.
///
/// # Example
/// `rotate_picks::rising(world)` is 45.0 when the Y axis of the sketch goes up.
pub(super) fn rising(world: &BddWorld) -> f64 {
    let along = |axis: Place| pick::to_view(world, axis);
    let ([x, _], [_, y]) = (along([1.0, 0.0]), along([0.0, 1.0]));
    45.0 * (x * y).signum()
}

/// The numbers of the sloping line and of the first level line.
///
/// # Example
/// `rotate_tool::pick_lines(world, &rotate_picks::pair(world))`
pub(super) fn pair(world: &BddWorld) -> [usize; 2] {
    [diagonal(world).number, upper_line(world).number]
}

/// Select the source line and the sketch origin as the center in the open panel.
///
/// # Example
/// `rotate_picks::source_about_origin(world)`
pub(super) fn source_about_origin(world: &mut BddWorld) {
    rotate_tool::pick_lines(world, &[0]);
    rotate_tool::pick_center(world, ORIGIN);
}

/// Select the circle and the sketch origin as the center in the open panel.
///
/// # Example
/// `rotate_picks::circle_about_origin(world)`
pub(super) fn circle_about_origin(world: &mut BddWorld) {
    pick::click(world, Target::CirclePerimeter);
    rotate_tool::keep_kind(world, "circle");
    rotate_tool::pick_center(world, ORIGIN);
}

/// Rotate the circle and undo that, thus the menu of Angle has a recent value and the sketch has no
/// change.
///
/// # Example
/// `rotate_picks::leave_recent_angle(world)`
pub(super) fn leave_recent_angle(world: &mut BddWorld) {
    rotate_tool::open(world);
    circle_about_origin(world);
    rotate_tool::enter_angle(world, &["9", "0"]);
    rotate_tool::apply(world);
    rotate_state::is_turned(world, 90.0);
    rotate_tool::finish(world);
    super::super::shared::undo(world);
    rotate_state::is_at(world, 1);
    rotate_state::note(world);
}

/// Apply a copy of the source line at 90 degrees around the sketch origin, and click Done.
///
/// # Example
/// `rotate_picks::copy_quarter_turn(world, false)`
pub(super) fn copy_quarter_turn(world: &mut BddWorld, precise: bool) {
    rotate_tool::open(world);
    if precise {
        rotate_tool::set_option(world, rotate_tool::PRECISE, true);
    }
    rotate_tool::set_option(world, "Copy", true);
    source_about_origin(world);
    rotate_tool::enter_angle(world, &["9", "0"]);
    rotate_tool::apply(world);
    rotate_state::is_copied(world, 90.0);
    rotate_tool::finish(world);
}

/// Select the diagonal, or both lines, and the lower end of the diagonal as the center.
///
/// # Example
/// `rotate_picks::about_lower_end(world)` after the click on the diagonal.
pub(super) fn about_lower_end(world: &mut BddWorld) {
    let center = lower_end(&diagonal(world));
    rotate_tool::pick_center(world, center);
}

/// Click only the diagonal in the open panel.
///
/// # Example
/// `rotate_picks::only_diagonal(world)`
pub(super) fn only_diagonal(world: &mut BddWorld) {
    let number = diagonal(world).number;
    rotate_tool::pick_lines(world, &[number]);
}

/// Click the upper level line in the open panel.
///
/// # Example
/// `rotate_picks::only_upper_line(world)`
pub(super) fn only_upper_line(world: &mut BddWorld) {
    let number = upper_line(world).number;
    rotate_tool::pick_lines(world, &[number]);
}

/// Click the left end of the upper level line as the center.
///
/// # Example
/// `rotate_picks::about_left_end(world)`
pub(super) fn about_left_end(world: &mut BddWorld) {
    let [center, _] = upper_line(world).ends;
    rotate_tool::pick_center(world, center);
}

/// Start Rotate for one line with the optimization, and without Copy.
///
/// # Example
/// `rotate_picks::start_with_upper_line(world)`
pub(super) fn start_with_upper_line(world: &mut BddWorld) {
    rotate_tool::open(world);
    rotate_tool::set_option(world, "Copy", false);
    rotate_tool::set_option(world, OPTIMIZE, true);
    only_upper_line(world);
    rotate_tool::asks_for_center(world);
}

/// The left end of the upper level line.
///
/// # Example
/// `rotate_picks::upper_left_end(world)`
pub(super) fn upper_left_end(world: &BddWorld) -> Place {
    upper_line(world).ends[0]
}

/// The lower and the upper end of the diagonal.
///
/// # Example
/// `let [lower, upper] = rotate_picks::diagonal_ends(world);`
pub(super) fn diagonal_ends(world: &BddWorld) -> [Place; 2] {
    let line = diagonal(world);
    let lower = lower_end(&line);
    let [left, right] = line.ends;
    [lower, if lower == left { right } else { left }]
}

/// Click the curve of the only ellipse in the open panel.
///
/// # Example
/// `rotate_picks::ellipse(world)`
pub(super) fn ellipse(world: &mut BddWorld) {
    let rows = active_sketch_entities(world);
    let row = rows.iter().find(|row| row.kind == "ellipse");
    let row = row.expect("sketch: expected an ellipse");
    let [x, y] = super::super::shared_asserts::entity_points_cm(row)[0];
    let [major, minor] = saved_radii(world);
    let (sin, cos) = ON_ELLIPSE.sin_cos();
    pick::look_at_area(world, [x, y], 4.0 * major);
    pick::click(world, Target::At([x + major * cos, y + minor * sin]));
    rotate_tool::keep_kind(world, "ellipse");
}

/// The contract gives only the center of an ellipse, thus its size comes from the open file. The
/// major axes of the fixtures are along the X axis of the sketch.
pub(super) fn saved_radii(world: &BddWorld) -> [f64; 2] {
    let path = world.shell.active_document_path.as_ref();
    let path = path.expect("the file of the open document");
    let text = std::fs::read_to_string(path);
    let text = text.unwrap_or_else(|cause| panic!("read {path:?}: {cause}"));
    radii_in(&text).unwrap_or_else(|| panic!("{path:?}: expected an ellipse with two radii"))
}

fn radii_in(text: &str) -> Option<[f64; 2]> {
    let (_, rest) = text.split_once("radii:")?;
    let mut numbers = rest.lines().skip(1).map_while(|line| {
        let number = line.trim().strip_prefix("- ")?;
        number.parse::<f64>().ok()
    });
    Some([numbers.next()?, numbers.next()?])
}

/// The copy of the source is higher than the sketch origin and to the left of it.
///
/// # Example
/// `rotate_picks::copy_is_above_left(world)`
pub(super) fn copy_is_above_left(world: &BddWorld) {
    let [from, to] = line_tool::ends(world, 1);
    let middle = [0, 1].map(|axis| (from[axis] + to[axis]) * 0.5);
    let [right, up] = pick::to_view(world, middle);
    assert!(
        right < 0.0 && up > 0.0,
        "copied line: expected above-left of the origin, got {right} mm right and {up} mm up"
    );
}

/// The selected lines have the color of the selection. The pointer goes away from them first.
///
/// # Example
/// `rotate_picks::are_highlighted(world)`
pub(super) fn are_highlighted(world: &mut BddWorld) {
    pick::hover(world, Target::Empty);
    for curve in rotate_state::turned_sources(world, 0.0) {
        let [from, to] = curve.points[..] else {
            panic!("source {curve:?}: expected a line");
        };
        // A third of the line is away from its ends and from the mark at its middle.
        let place = [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) / 3.0);
        pick::has_selection_color(world, place, true);
    }
}

/// Rotate offers a selection of geometry, not of the center.
///
/// # Example
/// `rotate_picks::asks_for_geometry(world)`
pub(super) fn asks_for_geometry(world: &BddWorld) {
    expect::panel_open(world, &[rotate_tool::PANEL], true);
    expect::status(world, &["geometry"]);
}

#[cfg(test)]
mod tests {
    use super::{SeenLine, lower_end, radii_in};

    fn seen(pixels: [[i16; 2]; 2]) -> SeenLine {
        SeenLine {
            number: 0,
            ends: [[0.0, 0.0], [1.0, 1.0]],
            pixels,
        }
    }

    #[test]
    fn a_line_with_one_pixel_of_height_is_level() {
        assert!(seen([[100, 300], [480, 301]]).is_level());
        assert!(!seen([[100, 300], [480, 200]]).is_level());
    }

    #[test]
    fn the_lower_end_has_the_larger_screen_height() {
        assert_eq!(lower_end(&seen([[100, 300], [480, 200]])), [0.0, 0.0]);
        assert_eq!(lower_end(&seen([[100, 200], [480, 300]])), [1.0, 1.0]);
    }

    #[test]
    fn the_radii_come_from_the_lines_after_their_name() {
        let text = "major_axis:\n  - 1.0\nradii:\n  - 0.8\n  - 0.4\nsplines: []";
        assert_eq!(radii_in(text), Some([0.8, 0.4]));
        assert_eq!(radii_in("radii:\nsplines: []"), None);
    }
}
