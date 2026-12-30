// SPDX-License-Identifier: GPL-2.0-only
//! Real pointer input on the curves of the active sketch (#4401).
//!
//! A step that says "clicks the line" must move the pointer to the line. These functions find
//! the place from the entities, the sketch plane, and the camera. A step fails if the sketch
//! does not have the thing that the step names.

mod chooser;
mod framing;
mod glyph;
mod ink;
mod sector;
mod seed;
mod shapes;
#[cfg(test)]
mod tests;
mod tint;
mod view;

pub(super) use chooser::{candidate_count, click_chooser_area, cue_is_shown};
pub(crate) use chooser::{
    choose_candidate, choose_row, chooser_closed, chooser_counts, chooser_lists, chooser_open,
};
pub(super) use framing::{
    from_view, look_above_menu, look_at_area, look_at_curves, look_at_scale, look_at_sketch,
    to_view,
};
pub(super) use glyph::{
    click_former_lower_glyph, click_glyph, click_other_horizontal_glyph, click_other_top_glyph,
    click_same_glyph, hide_glyph, right_click_glyph,
};
pub(super) use ink::{
    area_has_selection_color, has_selection_color, newest_point_is_cross, pixel_is_selected,
    point_is_cross, target_has_selection_color, target_is_green,
};
pub(crate) use ink::{pixel_has_selection_color, pixel_is_green};
pub(super) use seed::{
    seed_crossed_rectangle, seed_dimensioned_arc, seed_rectangle, seed_rectangle_and_circle,
    seed_separate_line,
};
pub(super) use shapes::Side;
pub(super) use tint::{has_selection_tint, note_background};

use super::{shared::active_sketch_index, shared_asserts::active_sketch_entities};
use crate::{a11y::A11yNode, world::BddWorld};
use oblikovati_api::wire::{SketchArgs, SketchCoordinateFrameArgs};
use shapes::ScreenSketch;
use view::{Pixel, SketchView};

/// Space between the text of a dimension and the pick on its line, in pixels.
const BESIDE_TEXT: f64 = 14.0;

/// A place of the active sketch that a step names.
#[derive(Clone, Copy, Debug)]
pub(super) enum Target {
    /// A side of the rectangle, away from its ends.
    Edge(Side),
    UpperLeftCorner,
    /// The line that is not a side of a rectangle, away from its ends.
    Line,
    LineEnd,
    /// The line and the left side of the rectangle.
    Crossing,
    /// The start of a branch line on a side of the rectangle.
    Junction,
    CircleCenter,
    CirclePerimeter,
    Arc,
    /// On the arc near its start, away from its middle.
    ArcNearStart,
    /// As `ArcNearStart`, for an arc of more than half a turn. The contract does not give the
    /// direction of an arc, thus the step must say it.
    MajorArcNearStart,
    DimensionText,
    /// The line of a linear dimension, beside its text.
    DimensionLine,
    /// The radius leader, between its text and the arc.
    RadiusLeader,
    /// The place where the radius leader touches the arc.
    RadiusLeaderEnd,
    /// A place on the sketch plane, in centimeters.
    At([f64; 2]),
    /// A free place in the sector of this angle, in degrees, between two of the lines.
    Sector(f64),
    /// Straight to the right of the middle of the first line, away from all curves.
    BesideLine,
    Empty,
}

/// The pixel of a place on the sketch plane, in centimeters.
///
/// # Example
/// `pick::pixel_at(world, [0.0; 2])` is the pixel of the origin.
pub(super) fn pixel_at(world: &BddWorld, at: [f64; 2]) -> [i16; 2] {
    let pixel = screen_sketch(world).1.pixel(at);
    pixel
        .unwrap_or_else(|| panic!("place {at:?}: expected in the view"))
        .map(|part| part.round() as i16)
}

/// The pixels of many places on the sketch plane, in centimeters. It reads the view only one time.
///
/// # Example
/// `pick::pixels_at(world, &[[0.0; 2], [1.0, 0.0]])`
pub(super) fn pixels_at(world: &BddWorld, places: &[[f64; 2]]) -> Vec<[i16; 2]> {
    let view = screen_sketch(world).1;
    let pixel = |at: &[f64; 2]| {
        let pixel = view.pixel(*at);
        rounded(pixel.unwrap_or_else(|| panic!("place {at:?}: expected in the view")))
    };
    places.iter().map(pixel).collect()
}

/// The places on the screen of the four sides of the rectangle, in the order of [`Side`]: the height
/// of a level side, and the distance from the left for an upright side.
///
/// # Example
/// `pick::sides_on_screen(world)[Side::Top as usize]`
pub(super) fn sides_on_screen(world: &BddWorld) -> [f64; 4] {
    let shapes = screen_sketch(world).0;
    let place = |side: Side, axis: usize| {
        let edge = shapes.edge(side);
        edge.unwrap_or_else(|cause| panic!("side {side:?}: {cause}"))[axis]
    };
    [
        (Side::Top, 1),
        (Side::Left, 0),
        (Side::Right, 0),
        (Side::Bottom, 1),
    ]
    .map(|(side, axis)| place(side, axis))
}

/// # Example
/// `pick::click(world, Target::Edge(Side::Top))`
pub(super) fn click(world: &mut BddWorld, target: Target) {
    let at = locate(world, target);
    world.click_at(at).expect("click on the sketch");
}

/// # Example
/// `pick::right_click(world, Target::Empty)`
pub(super) fn right_click(world: &mut BddWorld, target: Target) {
    let at = locate(world, target);
    world.right_click_at(at).expect("right-click on the sketch");
}

/// # Example
/// `pick::double_click(world, Target::DimensionText)`
pub(super) fn double_click(world: &mut BddWorld, target: Target) {
    let at = locate(world, target);
    world
        .double_click_at(at)
        .expect("double-click on the sketch");
}

/// # Example
/// `pick::hover(world, Target::Line)`
pub(super) fn hover(world: &mut BddWorld, target: Target) {
    let at = locate(world, target);
    world.hover_at(at).expect("move the pointer on the sketch");
}

/// Click two different empty places, such as the ends of a new line.
///
/// # Example
/// `pick::click_two_places(world)`
pub(super) fn click_two_places(world: &mut BddWorld) {
    let (shapes, view) = screen_sketch(world);
    let first = shapes.empty_place(view.window(), &[]);
    let second = shapes.empty_place(view.window(), &[first]);
    for place in [first, second] {
        world.click_at(rounded(place)).expect("click on the sketch");
    }
}

/// A curve this near to its center cannot be clicked: the center takes the click.
const SMALL_RADIUS: f64 = 24.0;

pub(super) fn locate(world: &BddWorld, target: Target) -> [i16; 2] {
    let round = match target {
        Target::CirclePerimeter => Some("circle"),
        Target::Arc | Target::ArcNearStart | Target::MajorArcNearStart => Some("arc"),
        _ => None,
    };
    let radius = |kind| screen_sketch(world).0.radius_of(kind);
    if let Some(kind) = round.filter(|kind| radius(kind).is_some_and(|r| r < SMALL_RADIUS)) {
        framing::look_at_round(world, kind);
    }
    let (shapes, view) = screen_sketch(world);
    let place = match target {
        Target::Edge(side) => shapes.edge(side),
        Target::UpperLeftCorner => shapes.upper_left_corner(),
        Target::Line => shapes.line(),
        Target::LineEnd => shapes.line_end(),
        Target::Crossing => shapes.crossing(),
        Target::Junction => shapes.junction(),
        Target::CircleCenter => shapes.circle_center(),
        Target::CirclePerimeter => shapes.circle_perimeter(),
        Target::Arc => shapes.arc(),
        Target::ArcNearStart => shapes.arc_near_start(),
        Target::MajorArcNearStart => shapes.major_arc_near_start(),
        Target::At(at) => view
            .pixel(at)
            .ok_or_else(|| "expected a place in the view".into()),
        Target::BesideLine => shapes.beside_line(),
        Target::Empty => Ok(shapes.empty_place(view.window(), &label_places(world))),
        Target::Sector(degrees) => {
            shapes.place_in_sector(view.window(), &label_places(world), degrees)
        }
        _ => on_dimension(world, &shapes, target),
    };
    rounded(place.unwrap_or_else(|cause| panic!("{target:?}: {cause}")))
}

/// The places of the texts of the dimensions and of the other labels with a number.
fn label_places(world: &BddWorld) -> Vec<Pixel> {
    let nodes = world.query_widgets().unwrap_or_default().into_iter();
    let has_number = |node: &A11yNode| node.name.contains(|c: char| c.is_ascii_digit());
    let places = nodes.filter(has_number).filter_map(|node| node.center());
    places.map(|at| at.map(f64::from)).collect()
}

/// The place in `bounds` that is farthest from each curve: a click on a text can also touch the
/// curve behind it.
///
/// # Example
/// `pick::clear_place(world, [100, 50, 40, 14])`
pub(super) fn clear_place(world: &BddWorld, bounds: [i16; 4]) -> [i16; 2] {
    let (shapes, _) = screen_sketch(world);
    rounded(shapes.clear_place(bounds.map(f64::from)))
}

fn on_dimension(world: &BddWorld, shapes: &ScreenSketch, target: Target) -> Result<Pixel, String> {
    let [x, y, width, height] = dimension_bounds(world)?;
    let text = [x + width * 0.5, y + height * 0.5];
    match target {
        Target::DimensionLine => Ok([x + width + BESIDE_TEXT, text[1]]),
        Target::RadiusLeaderEnd => shapes.leader_end(shapes.leader_start(text, [width, height])?),
        Target::RadiusLeader => {
            let start = shapes.leader_start(text, [width, height])?;
            let end = shapes.leader_end(start)?;
            Ok([0, 1].map(|i| (start[i] + end[i]) * 0.5))
        }
        _ => Ok(text),
    }
}

/// The screen bounds of the text of the first dimension of the active sketch.
fn dimension_bounds(world: &BddWorld) -> Result<[f64; 4], String> {
    let sketch_index = active_sketch_index(world);
    let client = world.client()?;
    let listed = client.sketch().dimensions(&SketchArgs { sketch_index });
    let listed = listed.map_err(|cause| format!("sketch.dimensions: {cause}"))?;
    let dimensions = listed.dimensions.unwrap_or_default();
    let first = dimensions.first();
    let first = first.ok_or("active sketch: expected a dimension, got none")?;
    let millimetres = first.value * 10.0;
    let nodes = world.query_widgets()?;
    let bounds = dimension_node(&nodes, millimetres).and_then(|node| node.bounds);
    let missing = || {
        format!(
            "dimension {}: expected the text {millimetres} mm",
            first.name
        )
    };
    bounds.map(|b| b.map(f64::from)).ok_or_else(missing)
}

/// The label of the canvas that shows the length `millimetres`.
fn dimension_node(nodes: &[A11yNode], millimetres: f64) -> Option<&A11yNode> {
    nodes.iter().find(|node| {
        let number = node.name.trim_matches(|c: char| !c.is_ascii_digit());
        let shown = number.parse::<f64>().ok();
        let near = shown.is_some_and(|shown| (shown - millimetres).abs() < 0.01);
        near && node.role != "button" && node.center().is_some()
    })
}

fn screen_sketch(world: &BddWorld) -> (ScreenSketch, SketchView) {
    let sketch_index = active_sketch_index(world);
    let client = world.client().expect("wire client");
    let camera = client.view().camera().expect("view.getCamera");
    let args = SketchCoordinateFrameArgs { sketch_index };
    let frame = client.sketch().coordinate_frame(&args);
    let frame = frame.expect("sketch.getCoordinateFrame");
    let window = world.shell.os_window.as_ref().expect("live OS window");
    let view = SketchView::new(&camera, &frame, window.bounds).expect("sketch view");
    let shapes = ScreenSketch::new(&active_sketch_entities(world), &view);
    (shapes, view)
}

fn rounded(place: Pixel) -> [i16; 2] {
    place.map(|value| value.round() as i16)
}
