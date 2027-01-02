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
pub use crate::steps::sketch::pick::dimension::{dimension_node, on_dimension};
pub use crate::steps::sketch::pick::framing::{look_at_area, look_at_sketch};
pub use crate::steps::sketch::pick::ink::{
    area_has_selection_color, has_selection_color, pixel_has_selection_color, pixel_is_green,
    pixel_is_selected,
};
use crate::steps::sketch::pick::menu_room::MenuRows;
use crate::steps::sketch::pick::shapes::ScreenSketch;
pub use crate::steps::sketch::pick::shapes::Side;
pub use crate::steps::sketch::pick::uncovered::{places_on, target_has_selection_color};
use crate::steps::sketch::pick::view::SketchView;
use crate::steps::sketch::shared::active_sketch_index;
use crate::steps::sketch::shared_asserts::active_sketch_entities;
use crate::steps::sketch::splines_ellipse_group::ellipse_pick::covered_areas;
use crate::world::BddWorld;
use oblikovati_api::wire::SketchCoordinateFrameArgs;

pub mod bends;
pub mod chooser;
pub mod dimension;
pub mod framing;
pub mod ink;
pub mod menu_room;
pub mod planar;
pub mod sector;
pub mod shapes;
pub mod uncovered;
pub mod view;

#[cfg(test)]
mod tests;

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
    /// The left one of the two lines from the measured curve to the line of a level dimension.
    DimensionExtension,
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
    let at = place_for_menu(world, target);
    world.right_click_at(at).expect("right-click on the sketch");
}

/// The number of items that the user cannot see at all after a right-click on `target`: curves of the
/// sketch, and `target` itself.
///
/// # Example
/// `pick::hidden_by_menu_on(world, Target::CirclePerimeter) == 0`
pub fn hidden_by_menu_on(world: &BddWorld, target: Target) -> usize {
    let at = place_for_menu(world, target).map(f64::from);
    let (shapes, view) = screen_sketch(world);
    let rows = match target {
        Target::DimensionText
        | Target::DimensionLine
        | Target::DimensionExtension
        | Target::RadiusLeader
        | Target::RadiusLeaderEnd => MenuRows::OfMark,
        _ => MenuRows::OfCurve,
    };
    let menu = (view.window(), rows);
    let mut own = places_on(world, target).into_iter();
    let is_hidden = own.all(|part| menu_room::is_hidden(at, menu, part.map(f64::from)));
    // The menu of a dimension text always covers the text.
    let is_hidden = !matches!(target, Target::DimensionText) && is_hidden;
    shapes.hidden_by_menu(menu, at).0 + usize::from(is_hidden)
}

/// The menu covers what is below and beside the click. A round item and a leader keep their upper
/// part in view when the click is on their lowest place (#4430).
fn place_for_menu(world: &BddWorld, target: Target) -> [i16; 2] {
    match target {
        Target::Empty => {
            let (shapes, view) = screen_sketch(world);
            let blocked = blocked_areas(world);
            rounded(shapes.menu_place(view.window(), &label_places(world), &blocked))
        }
        Target::CirclePerimeter | Target::RadiusLeader => {
            let places = places_on(world, target).into_iter();
            places.max_by_key(|at| at[1]).expect("a place on the item")
        }
        _ => locate(world, target),
    }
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
        _ => on_dimension(world, (&shapes, &view), target),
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

/// The windows of the tools and the cue of the last click: a right click there is not for the sketch.
fn blocked_areas(world: &BddWorld) -> Vec<[i16; 4]> {
    let nodes = world.query_widgets().unwrap_or_default().into_iter();
    let panels = nodes.filter(|node| node.role == "dialog");
    let panels = panels.filter_map(|node| node.bounds);
    panels.chain(covered_areas(world)).collect()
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
