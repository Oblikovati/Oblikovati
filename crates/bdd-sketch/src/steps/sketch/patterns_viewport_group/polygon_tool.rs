// SPDX-License-Identifier: GPL-2.0-only
//! The Polygon command in the live window (#4430). Each step works in its panel and on the sketch
//! plane, thus no polygon comes from the API.

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::round_tool;
use crate::steps::sketch::pick::{self, Target};
use crate::world::BddWorld;

type Place = [f64; 2];

/// The center and the size point that the scenario names, in centimeters.
const NAMED_PLACES: &str = "polygon_places";
/// The clear places of an empty sketch, in centimeters.
const CLEAR_PLACES: [Place; 2] = [[0.0, 0.0], [0.8, 0.0]];
/// A polygon of an earlier step is here, away from [`CLEAR_PLACES`].
const EARLIER_PLACES: [Place; 2] = [[-2.5, 0.0], [-1.7, 0.0]];
/// The view has space for the two polygons, in centimeters.
const VIEW: (Place, f64) = ([-1.0, 0.0], 5.0);
/// Pixels for each millimeter while the user clicks a named place.
const EXACT_SCALE: f64 = 2000.0;
/// A click at that scale is at most one pixel from the named place, in centimeters.
pub(super) const CLICK_CM: f64 = 0.1 / EXACT_SCALE;
/// The named polygon fills this part of its view.
const AROUND: f64 = 4.0;
const SIDES: &str = "Sides";
const MODES: [&str; 2] = ["Inscribed", "Circumscribed"];

/// The number of sides and the mode of the panel.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shape {
    pub sides: &'static str,
    pub circumscribed: bool,
}

/// Six sides with corners on the circle, as most scenarios start.
pub(super) const SIX_INSCRIBED: Shape = Shape {
    sides: "6",
    circumscribed: false,
};

/// Keep the places that the scenario gives, in millimeters, and look at them.
///
/// # Example
/// `polygon_tool::name_places(world, [[-79.636, 9.477], [-68.33, 9.477]])`
pub(super) fn name_places(world: &mut BddWorld, millimetres: [Place; 2]) {
    let [center, size] = millimetres.map(|place| place.map(|part| part / 10.0));
    let text = serde_json::to_string(&[center, size]).expect("places as JSON");
    world.sketch.kv.insert(NAMED_PLACES.into(), text);
    pick::look_at_area(world, center, (size[0] - center[0]).abs() * AROUND);
}

/// The center and the size point for the next polygon, in centimeters.
///
/// # Example
/// `let [center, size] = polygon_tool::places(world);`
pub(super) fn places(world: &BddWorld) -> [Place; 2] {
    let named = world.sketch.kv.get(NAMED_PLACES);
    named.map_or(CLEAR_PLACES, |text| {
        serde_json::from_str(text).expect("places as JSON")
    })
}

/// Look at the clear places. They must be in the view and without a curve.
///
/// # Example
/// `polygon_tool::show_clear_places(world)`
pub(super) fn show_clear_places(world: &BddWorld) {
    let (middle, size) = VIEW;
    pick::look_at_area(world, middle, size);
    let entities = ops::active_sketch_entities(world);
    let curves: Vec<_> = entities.iter().filter(|row| row.kind != "point").collect();
    assert!(
        curves.is_empty(),
        "sketch: expected no curve at the polygon places, got {curves:?}"
    );
}

/// The number of the upper side of the hexagons in the fixtures.
pub(super) const UPPER_SIDE: usize = 1;
/// The text of the horizontal size of a small hexagon is here, in centimeters.
pub(super) const ABOVE: Place = [0.0, 0.3];

/// Look at a small hexagon at the origin and at the place of its size text above it.
///
/// # Example
/// `polygon_tool::show_hexagon(world)`
pub(super) fn show_hexagon(world: &BddWorld) {
    pick::look_at_area(world, [0.0, 0.1], 0.9);
}

/// Start Polygon and wait for its panel.
///
/// # Example
/// `polygon_tool::open(world)`
pub(super) fn open(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Polygon");
    expect::status(world, &["center"]);
    expect::panel_open(world, &["Polygon"], true);
}

/// Give the open panel its number of sides and its mode.
///
/// # Example
/// `polygon_tool::set_shape(world, SIX_INSCRIBED)`
pub(super) fn set_shape(world: &mut BddWorld, shape: Shape) {
    set_sides(world, shape.sides);
    set_mode(world, shape.circumscribed);
}

/// Type the number of sides in place of the old one.
///
/// # Example
/// `polygon_tool::set_sides(world, "121")`
pub(super) fn set_sides(world: &mut BddWorld, sides: &str) {
    ops::set_field(world, SIDES, sides);
    expect::field_value(world, SIDES, sides);
}

/// Click the icon of Circumscribed, or the icon of Inscribed when it is off.
///
/// # Example
/// `polygon_tool::set_mode(world, true)`
pub(super) fn set_mode(world: &mut BddWorld, circumscribed: bool) {
    let mode = MODES[usize::from(circumscribed)];
    let clicked = world.click_widget_with_role(mode, "radio button");
    clicked.unwrap_or_else(|cause| panic!("Polygon mode {mode:?}: {cause}"));
    expect::radio_chosen(world, mode);
}

/// Click the center of the next polygon.
///
/// # Example
/// `polygon_tool::click_center(world)`
pub(super) fn click_center(world: &mut BddWorld) {
    let [center, _] = places(world);
    click_place(world, center);
}

/// Click the size point of the next polygon.
///
/// # Example
/// `polygon_tool::click_size(world)`
pub(super) fn click_size(world: &mut BddWorld) {
    let [_, size] = places(world);
    click_place(world, size);
}

/// A named place has three digits after the point in millimeters, thus the user zooms in for the
/// click and then looks at the area of the polygon again.
fn click_place(world: &mut BddWorld, place: Place) {
    if !world.sketch.kv.contains_key(NAMED_PLACES) {
        return pick::click(world, Target::At(place));
    }
    pick::look_at_scale(world, place, EXACT_SCALE);
    pick::click(world, Target::At(place));
    let [center, size] = places(world);
    pick::look_at_area(world, center, (size[0] - center[0]).abs() * AROUND);
}

/// Click the two places of a polygon.
///
/// # Example
/// `polygon_tool::place(world)`
pub(super) fn place(world: &mut BddWorld) {
    click_center(world);
    expect::status(world, &["point on polygon"]);
    click_size(world);
}

/// Draw a polygon at the places of the scenario and leave the command.
///
/// # Example
/// `polygon_tool::draw(world, SIX_INSCRIBED)`
pub(super) fn draw(world: &mut BddWorld, shape: Shape) {
    open(world);
    set_shape(world, shape);
    place(world);
    has_curves(world, shape);
    round_tool::leave(world);
}

/// Draw a polygon away from the clear places and leave the command.
///
/// # Example
/// `polygon_tool::draw_earlier(world, SIX_INSCRIBED)`
pub(super) fn draw_earlier(world: &mut BddWorld, shape: Shape) {
    show_clear_places(world);
    open(world);
    set_shape(world, shape);
    for place in EARLIER_PLACES {
        pick::click(world, Target::At(place));
    }
    has_curves(world, shape);
    round_tool::leave(world);
}

fn has_curves(world: &BddWorld, shape: Shape) {
    let sides = shape.sides.parse().expect("a number of sides");
    super::super::trace::has_new(world, "line", sides);
}
