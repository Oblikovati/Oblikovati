// SPDX-License-Identifier: GPL-2.0-only
//! The sides and the corners of the image Image2 in the live view (#4430). The place of the image
//! is the pixel of its insertion, and its size is the size that the scenario gives for its file.

use super::{
    image_tool::{self, LOWER_RIGHT},
    ops,
};
use crate::{
    steps::{
        expect,
        sketch::{
            image_view::{self, Area},
            measure_tool,
            pick::{self, Target},
            shared::open_folded_tool,
        },
    },
    world::BddWorld,
};

/// The width and the height of the picture in centimeters.
const SIZE: [f64; 2] = [2.2575, 1.6931];
/// A place on a side that is not its middle and not an end.
const ALONG: f64 = 0.3;
/// The vertical distance of the move, in pixels.
const LIFT: i16 = 100;
/// A line of the frame, and its mixed edge, is not wider than this number of pixels.
const LINE: i16 = 4;
/// The size of the view in centimeters: the sides are then far from each other for a click.
const VIEW_CM: f64 = 10.0;
/// The place of the lower left corner in the view: Measure and Scale open to the left of it, and
/// Move opens to the right.
const IN_VIEW: [f64; 2] = [0.68, 0.85];
/// The state of the scenario has the corners of the inserted image under this name.
const CORNERS: &str = "image_corners";
type Place = [f64; 2];

/// Keep the picture and the place of the image as it was inserted, and look at it more closely.
///
/// # Example
/// `image_frame::note(world)`
pub(super) fn note(world: &mut BddWorld) {
    // The click gave the place of the corner with the smallest X and the largest Y.
    let [x, y] = place_of(world, image_tool::pixel_of(world, LOWER_RIGHT));
    let [far, low] = [x + SIZE[0], y - SIZE[1]];
    let corners = [[x, low], [far, low], [far, y], [x, y]];
    let text = serde_json::to_string(&corners).expect("places as JSON");
    world.sketch.kv.insert(CORNERS.into(), text);
    look_closely(world);
    let area = area(world, 1.0, 0);
    image_view::is_shown_in(world, area, true);
    image_view::note(world, area);
}

/// Show the image at the same place and size as at `note`. Other steps look at the complete sketch.
///
/// # Example
/// `image_frame::look_closely(world)`
pub(super) fn look_closely(world: &BddWorld) {
    let corner = lower_left(world);
    pick::look_at_area(world, corner, VIEW_CM);
    let wanted = place_of(world, image_tool::pixel_of(world, IN_VIEW));
    let middle = [0, 1].map(|axis| 2.0 * corner[axis] - wanted[axis]);
    pick::look_at_area(world, middle, VIEW_CM);
}

/// The place on the sketch plane, in centimeters, of a pixel. The view looks at the sketch.
fn place_of(world: &BddWorld, pixel: [i16; 2]) -> Place {
    let view = pick::screen_sketch(world).1;
    let at = |place| view.pixel(place).expect("a place in the view");
    let [origin, right, up] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]].map(at);
    solved(origin, [right, up], pixel.map(f64::from))
}

/// The parts of the two axes that lead from `origin` to `pixel`.
fn solved(origin: Place, [right, up]: [Place; 2], pixel: Place) -> Place {
    let from = |to: Place| [to[0] - origin[0], to[1] - origin[1]];
    let [a, b, to] = [right, up, pixel].map(from);
    let cross = |p: Place, q: Place| p[0] * q[1] - p[1] * q[0];
    let area = cross(a, b);
    [cross(to, b) / area, cross(a, to) / area]
}

/// The corners on the sketch plane, in the order of the screen: lower left, lower right, upper
/// right, and upper left. The axes of the sketch can have other directions on the screen.
fn corners(world: &BddWorld) -> [Place; 4] {
    let noted = world.sketch.kv.get(CORNERS);
    let noted = noted.expect("image: expected an earlier step that notes its place");
    let corners: [Place; 4] = serde_json::from_str(noted).expect("places as JSON");
    let pixels = pick::pixels_at(world, &corners);
    let [left, low] = [0, 1].map(|axis| pixels.iter().map(|at| i32::from(at[axis])).sum::<i32>());
    let find = |is_left: bool, is_low: bool| {
        let mut all = corners.iter().zip(&pixels);
        let found = all.find(|(_, at)| {
            (i32::from(at[0]) * 4 < left) == is_left && (i32::from(at[1]) * 4 > low) == is_low
        });
        *found.expect("a corner of the image in each direction").0
    };
    [(true, true), (false, true), (false, false), (true, false)]
        .map(|(is_left, is_low)| find(is_left, is_low))
}

fn lower_left(world: &BddWorld) -> Place {
    corners(world)[0]
}

/// The corners after an enlargement about the lower left one.
fn enlarged(world: &BddWorld, factor: f64) -> [Place; 4] {
    let corners = corners(world);
    corners.map(|at| between(corners[0], at, factor))
}

/// The place that is `part` of the way from `from` to `to`.
fn between(from: Place, to: Place, part: f64) -> Place {
    [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * part)
}

/// The area of the screen of the image, `factor` times larger and `up` pixels higher.
fn area(world: &BddWorld, factor: f64, up: i16) -> Area {
    let [low, _, high, _] = enlarged(world, factor);
    let [left, bottom] = pick::pixel_at(world, low);
    let [right, top] = pick::pixel_at(world, high);
    [left, top - up, right - left, bottom - top]
}

/// The bitmap is as it was at `note`.
///
/// # Example
/// `image_frame::is_original(world)`
pub(super) fn is_original(world: &mut BddWorld) {
    let area = area(world, 1.0, 0);
    image_view::is_changed(world, area, false);
}

/// The bitmap is 100 pixels above its first place, and the lowest part of that place is empty.
///
/// # Example
/// `image_frame::is_lifted(world)`
pub(super) fn is_lifted(world: &mut BddWorld) {
    let moved = area(world, 1.0, LIFT);
    image_view::is_shown_in(world, moved, true);
    let [left, top, width, height] = area(world, 1.0, 0);
    let free = height.min(LIFT) - 2;
    let empty = [left, top + height - free, width, free];
    image_view::is_shown_in(world, empty, false);
}

/// The bitmap also fills the upper right quarter of the area that is two times larger.
///
/// # Example
/// `image_frame::is_enlarged(world)`
pub(super) fn is_enlarged(world: &mut BddWorld) {
    let quarter = upper_right_quarter(world);
    image_view::is_shown_in(world, quarter, true);
}

/// Only the frame of the enlarged image is there, and not its bitmap.
///
/// # Example
/// `image_frame::enlarged_frame_is_drawn(world)`
pub(super) fn enlarged_frame_is_drawn(world: &mut BddWorld) {
    let [_, _, right, left] = enlarged(world, 2.0);
    let at = pick::pixel_at(world, between(left, right, 1.0 - ALONG));
    pick::pixel_has_selection_color(world, at, true);
    let quarter = upper_right_quarter(world);
    image_view::is_shown_in(world, quarter, false);
}

/// The upper right quarter of the enlarged image, without the lines of its frame.
fn upper_right_quarter(world: &BddWorld) -> Area {
    let [left, top, width, height] = area(world, 2.0, 0);
    let half = [width / 2, height / 2];
    let size = half.map(|size| size - 2 * LINE);
    [left + half[0] + LINE, top + LINE, size[0], size[1]]
}

/// Drag from the interior and then from the upper right corner. A click on a free place beside the
/// image then clears the selection; a click at the end of the drag would be a double-click.
///
/// # Example
/// `image_frame::drag_interior_and_corner(world)`
pub(super) fn drag_interior_and_corner(world: &mut BddWorld) {
    let [low, right, high, _] = corners(world);
    let [free_x, free_y] = pick::pixel_at(world, right);
    for from in [between(low, high, 0.4), high] {
        let [x, y] = pick::pixel_at(world, from);
        let end = [x + 25, y - 35];
        world.drag_between([x, y], end, 6).expect("drag the image");
        let cleared = world.click_at([free_x + 40, free_y]);
        cleared.expect("click a free place");
        is_original(world);
    }
}

/// Start `tool` from the ribbon.
///
/// # Example
/// `image_frame::open_tool(world, "Move")`
pub(super) fn open_tool(world: &mut BddWorld, tool: &str) {
    open_folded_tool(world, "Modify", tool);
    expect::panel_open(world, &[tool], true);
}

/// Click the right side of the image for the open tool.
///
/// # Example
/// `image_frame::click_right_side(world)`
pub(super) fn click_right_side(world: &mut BddWorld) {
    let [right, _] = sides(world, 1.0);
    pick::click(world, right);
}

/// Uncheck "Optimize for Single Selection" of Move. With it, one pick ends the selection of the
/// geometry, and the button "Base Point" is not active because Move waits for that point already.
///
/// # Example
/// `image_frame::take_more_than_one(world)`
pub(super) fn take_more_than_one(world: &mut BddWorld) {
    let option = "Optimize for Single Selection";
    if world.find_widget(option).is_ok_and(|node| node.checked) {
        ops::click_ui(world, option);
    }
    expect::widget_checked(world, &[option], false);
}

/// End the selection of the geometry with the button of the open tool.
///
/// # Example
/// `image_frame::request_base(world)`
pub(super) fn request_base(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Base Point"], true);
    ops::click_ui(world, "Base Point");
    expect::status(world, &["base point"]);
}

/// Click the lower left corner of the image.
///
/// # Example
/// `image_frame::click_corner(world)`
pub(super) fn click_corner(world: &mut BddWorld) {
    let at = lower_left(world);
    pick::click(world, Target::At(at));
}

/// Click 100 pixels above the lower left corner.
///
/// # Example
/// `image_frame::click_above_corner(world)`
pub(super) fn click_above_corner(world: &mut BddWorld) {
    let [x, y] = pick::pixel_at(world, lower_left(world));
    world.click_at([x, y - LIFT]).expect("click the end point");
}

/// Measure the right and the lower side of the image that is `factor` times larger.
///
/// # Example
/// `image_frame::measure_sides(world, 2.0)`
pub(super) fn measure_sides(world: &mut BddWorld, factor: f64) {
    let sides = sides(world, factor);
    measure_tool::select(world, &sides);
}

/// Measure tells these lengths, the one of the right side before the one of the lower side.
///
/// # Example
/// `image_frame::lengths_are(world, ["Length 45.150 mm", "Length 33.862 mm"])`
pub(super) fn lengths_are(world: &BddWorld, expected: [&str; 2]) {
    measure_tool::reports(world, &expected);
    let rows = measure_tool::rows(world);
    let lengths: Vec<_> = rows
        .iter()
        .filter(|row| row.starts_with("Length "))
        .collect();
    assert_eq!(lengths, expected, "the right side, then the lower side");
}

/// Places on the right and on the lower side.
fn sides(world: &BddWorld, factor: f64) -> [Target; 2] {
    let [low, right, high, _] = enlarged(world, factor);
    [between(right, high, ALONG), between(low, right, ALONG)].map(Target::At)
}

#[cfg(test)]
mod tests {
    use super::solved;

    #[test]
    fn a_pixel_gives_its_place_on_the_sketch_plane() {
        let axes = [[140.0, 200.0], [100.0, 160.0]];
        assert_eq!(solved([100.0, 200.0], axes, [180.0, 120.0]), [2.0, 2.0]);
    }
}
