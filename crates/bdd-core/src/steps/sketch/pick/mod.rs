// SPDX-License-Identifier: GPL-2.0-only
//! Real pointer input on the curves of the active sketch (#4401).
//!
//! A step that says "clicks the line" must move the pointer to the line. These functions find
//! the place from the entities, the sketch plane, and the camera. A step fails if the sketch
//! does not have the thing that the step names.

use crate::a11y::A11yNode;
use crate::steps::camera_view::Pixel;
pub use crate::steps::sketch::pick::chooser::{
    candidate_count, choose_candidate, choose_row, chooser_closed, chooser_counts, chooser_lists,
    chooser_open,
};
pub use crate::steps::sketch::pick::framing::{look_at_area, look_at_sketch};
pub use crate::steps::sketch::pick::ink::{
    area_has_selection_color, has_selection_color, pixel_has_selection_color, pixel_is_green,
    pixel_is_selected,
};
use crate::steps::sketch::pick::shapes::ScreenSketch;
pub use crate::steps::sketch::pick::shapes::Side;
use crate::steps::sketch::pick::view::SketchView;
use crate::steps::sketch::shared::active_sketch_index;
use crate::steps::sketch::shared_asserts::active_sketch_entities;
use crate::world::BddWorld;
use oblikovati_api::wire::{SketchArgs, SketchCoordinateFrameArgs};

pub mod chooser;
pub mod framing;
pub mod ink;
pub mod sector;
pub mod shapes;
pub mod view;

#[cfg(test)]
mod tests;

/// Space between the text of a dimension and the pick on its line, in pixels.
pub const BESIDE_TEXT: f64 = 14.0;

/// A place of the active sketch that a step names.
#[derive(Clone, Copy, Debug)]
pub enum Target {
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
pub fn pixel_at(world: &BddWorld, at: [f64; 2]) -> [i16; 2] {
    let pixel = screen_sketch(world).1.pixel(at);
    pixel
        .unwrap_or_else(|| panic!("place {at:?}: expected in the view"))
        .map(|part| part.round() as i16)
}

/// The pixels of many places on the sketch plane, in centimeters. It reads the view only one time.
///
/// # Example
/// `pick::pixels_at(world, &[[0.0; 2], [1.0, 0.0]])`
pub fn pixels_at(world: &BddWorld, places: &[[f64; 2]]) -> Vec<[i16; 2]> {
    let view = screen_sketch(world).1;
    let pixel = |at: &[f64; 2]| {
        let pixel = view.pixel(*at);
        rounded(pixel.unwrap_or_else(|| panic!("place {at:?}: expected in the view")))
    };
    places.iter().map(pixel).collect()
}

/// # Example
/// `pick::click(world, Target::Edge(Side::Top))`
pub fn click(world: &mut BddWorld, target: Target) {
    let at = locate(world, target);
    world.click_at(at).expect("click on the sketch");
}

/// # Example
/// `pick::right_click(world, Target::Empty)`
pub fn right_click(world: &mut BddWorld, target: Target) {
    let at = locate(world, target);
    world.right_click_at(at).expect("right-click on the sketch");
}

/// # Example
/// `pick::hover(world, Target::Line)`
pub fn hover(world: &mut BddWorld, target: Target) {
    let at = locate(world, target);
    world.hover_at(at).expect("move the pointer on the sketch");
}

/// A curve this near to its center cannot be clicked: the center takes the click.
pub const SMALL_RADIUS: f64 = 24.0;

pub fn locate(world: &BddWorld, target: Target) -> [i16; 2] {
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
pub fn label_places(world: &BddWorld) -> Vec<Pixel> {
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
pub fn clear_place(world: &BddWorld, bounds: [i16; 4]) -> [i16; 2] {
    let (shapes, _) = screen_sketch(world);
    rounded(shapes.clear_place(bounds.map(f64::from)))
}

pub fn on_dimension(
    world: &BddWorld,
    shapes: &ScreenSketch,
    target: Target,
) -> Result<Pixel, String> {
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
pub fn dimension_bounds(world: &BddWorld) -> Result<[f64; 4], String> {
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
pub fn dimension_node(nodes: &[A11yNode], millimetres: f64) -> Option<&A11yNode> {
    nodes.iter().find(|node| {
        let number = node.name.trim_matches(|c: char| !c.is_ascii_digit());
        let shown = number.parse::<f64>().ok();
        let near = shown.is_some_and(|shown| (shown - millimetres).abs() < 0.01);
        near && node.role != "button" && node.center().is_some()
    })
}

pub fn screen_sketch(world: &BddWorld) -> (ScreenSketch, SketchView) {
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

pub fn rounded(place: Pixel) -> [i16; 2] {
    place.map(|value| value.round() as i16)
}
