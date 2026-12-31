// SPDX-License-Identifier: GPL-2.0-only
//! The places of the items of a 3D sketch in one oblique view, for clicks and color checks (#4431).
//!
//! The view shows a line along each axis as a line. A view along an axis shows it as a point.

use super::{length_dimension, menu_view};
use crate::steps::camera_view::Space;
use crate::steps::expect;
use crate::steps::sketch::{annotation, pixel_has_selection_color, pixel_is_green};
use crate::steps::sketch3d::click_target::nth_entity_click_target;
use crate::steps::sketch3d::constraint_ops::set_camera_view;
use crate::steps::sketch3d::equation_curve::body::{self, pixel_of};
use crate::steps::sketch3d::marks;
use crate::steps::sketch3d::shared_live::{
    CHANGE_TIME, active_sketch3d_index, sketch3d_entities, viewport_offset,
};
use crate::wait::wait_for;
use crate::world::BddWorld;
use oblikovati_api::wire::SketchArgs;

const TARGET: Space = [1.0, 1.0, 1.0];
/// So near that the menu of a click covers only a part of a line.
const NEAR_EYE: Space = [3.7, -4.0, 5.7];
/// The view for an arc or a planar sketch, which goes over the edge of the near view.
const FAR_EYE: Space = [5.0, -6.5, 8.0];
/// The view for a sketch with an arc: the arc is below the ribbon, and an item on the XY plane fits.
const ARC_EYE: Space = [5.0, -5.9, 8.4];
const ARC_TARGET: Space = [1.0, 1.6, 1.4];
/// Half of the width and of the height of the free part of the view, in pixels.
const FREE_HALF: [i16; 2] = [500, 360];
/// The distance from the eye to the crossing, in centimeters.
const SIGHT: f64 = 25.0;
/// The place of a right click on an arc, between its middle and its end.
const MENU_PART: f64 = 0.85;
/// Places on the first half of an arc, for a color check: the menu covers the other half.
const ARC_PARTS: [f64; 6] = [0.1, 0.25, 0.4, 0.55, 0.7, 0.85];
/// The direction of a click on a planar circle, in degrees, away from the axes.
const CIRCLE_CLICK: f64 = 217.0;
/// Directions around a planar circle for a color check, away from the axes. The menu covers some.
const CIRCLE_ANGLES: [f64; 8] = [20.0, 65.0, 110.0, 155.0, 200.0, 245.0, 290.0, 335.0];
/// The text of the dimension of the planar rectangle.
const PLANAR_LENGTH: &str = "40";
/// The place in the scenario state that tells whether the clicked dimension is the planar one.
const CLICKED_LENGTH: &str = "clicked_length_is_planar";

/// An item that a scenario points at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Aim {
    /// The middle of a line of the 3D sketch, in the order of creation.
    Segment(usize),
    /// The point where the second line starts on the first line.
    Joint,
    Arc,
    ArcCenter,
    Spline,
    /// The newest point of the 3D sketch.
    Point,
    /// The text of the length dimension.
    Length,
    /// The dimension line, away from the text.
    LengthLine,
    /// The extension line at the start of the first line.
    LengthExtension,
    /// The mark of a relation, in the order of the relations.
    Mark(usize),
    /// A place in the visible 2D sketch, in centimeters.
    Planar([f64; 2]),
    /// The circle around the origin of the visible 2D sketch, with its radius in centimeters.
    PlanarCircle(f64),
    PlanarLength,
    Empty,
}

/// Click `aim` with the left button.
///
/// # Example
/// `aim::click(world, Aim::Segment(0))`
pub(super) fn click(world: &mut BddWorld, aim: Aim) {
    let at = place(world, aim);
    let clicked = world.click_at(at);
    clicked.unwrap_or_else(|cause| panic!("click {aim:?} at {at:?}: {cause}"));
    if [Aim::Length, Aim::PlanarLength].contains(&aim) {
        let is_planar = aim == Aim::PlanarLength;
        let state = &mut world.sketch.kv;
        state.insert(CLICKED_LENGTH.into(), is_planar.to_string());
    }
}

/// The dimension that the user clicked last. A scenario calls it "the dimension".
///
/// # Example
/// `aim::clicked_length(world)`
pub(super) fn clicked_length(world: &BddWorld) -> Aim {
    match world.sketch.kv.get(CLICKED_LENGTH).map(String::as_str) {
        Some("true") => Aim::PlanarLength,
        _ => Aim::Length,
    }
}

/// Click `aim` with the right button.
///
/// # Example
/// `aim::right_click(world, Aim::Empty)`
pub(super) fn right_click(world: &mut BddWorld, aim: Aim) {
    let at = match aim {
        // The menu opens at the click. At the middle it covers all of the arc.
        Aim::Arc => {
            frame(world);
            let [_, middle, end] = arc_marks(world);
            pixel_of(world, on_arc(world, [middle, end], MENU_PART))
        }
        // The menu is wider than the line below the first mark.
        Aim::Mark(0) => {
            frame(world);
            // A planar sketch would go out of the nearer view.
            if !has_planar_sketch(world) {
                let line = ends(world, 0);
                menu_view::look_at_line(world, line, line_count(world) == 1);
            }
            place(world, aim)
        }
        _ => place(world, aim),
    };
    let clicked = world.right_click_at(at);
    clicked.unwrap_or_else(|cause| panic!("right-click {aim:?} at {at:?}: {cause}"));
}

/// The user selects `aim` and opens the menu of the selection in the empty view.
///
/// # Example
/// `aim::click_and_open_menu(world, Aim::Point)`
pub(super) fn click_and_open_menu(world: &mut BddWorld, aim: Aim) {
    click(world, aim);
    right_click(world, Aim::Empty);
}

/// `aim` is the only selected item. The model selection does not count a relation: its mark
/// tells the state.
///
/// # Example
/// `aim::is_selected(world, Aim::Mark(0))`
pub(super) fn is_selected(world: &mut BddWorld, aim: Aim) {
    let Aim::Mark(index) = aim else {
        expect::selected(world, 1);
        return has_selection_color(world, aim, true);
    };
    // The window can show no mark in the frame that opens a menu.
    let shown = || Some(marks::glyphs(world).len()).filter(|count| *count > index);
    let count = wait_for(CHANGE_TIME, shown).expect("the mark in the view");
    let wanted: Vec<bool> = (0..count).map(|other| other == index).collect();
    marks::selection_is(world, &wanted);
    expect::selected(world, 0);
}

/// The relation `mark` is the only selected item, and the view shows its line in blue.
///
/// # Example
/// `aim::relation_is_selected(world, 0, Aim::Segment(0))`
pub(super) fn relation_is_selected(world: &mut BddWorld, mark: usize, line: Aim) {
    is_selected(world, Aim::Mark(mark));
    has_selection_color(world, line, true);
}

/// The view shows `aim` in the color of the item below the pointer.
///
/// # Example
/// `aim::is_green(world, Aim::Segment(1))`
pub(super) fn is_green(world: &mut BddWorld, aim: Aim) {
    if let Aim::Segment(nth) = aim {
        let line = ends(world, nth);
        return body::line_is_green(world, line);
    }
    if aim == Aim::Arc {
        let [start, middle, _] = arc_marks(world);
        let places = ARC_PARTS.map(|part| on_arc(world, [start, middle], part));
        return body::curve_is_green(world, &places);
    }
    if let Aim::PlanarCircle(radius) = aim {
        let places = CIRCLE_ANGLES.map(|angle| on_circle(radius, angle));
        return body::curve_is_green(world, &places);
    }
    let at = place(world, aim);
    pixel_is_green(world, at);
}

/// The mark of the relation with an axis, such as "Z".
///
/// # Example
/// `aim::axis_mark(world, "Z")`
pub(super) fn axis_mark(world: &BddWorld, axis: &str) -> Aim {
    mark_named(world, &format!("Parallel to {axis} Axis"))
}

/// The first mark of the relation `name`.
///
/// # Example
/// `aim::mark_named(world, "Coincident")`
pub(super) fn mark_named(world: &BddWorld, name: &str) -> Aim {
    let wanted = format!("{name} constraint");
    let find = || {
        let glyphs = marks::glyphs(world);
        glyphs.iter().position(|glyph| glyph.name == wanted)
    };
    let index = wait_for(CHANGE_TIME, find);
    Aim::Mark(
        index.unwrap_or_else(|| panic!("{wanted:?}: expected it in {:?}", marks::glyphs(world))),
    )
}

/// The view shows `aim` in the color of the selection, or in a different one.
///
/// # Example
/// `aim::has_selection_color(world, Aim::Segment(1), false)`
pub(super) fn has_selection_color(world: &mut BddWorld, aim: Aim, chosen: bool) {
    leave_items(world);
    match aim {
        // The mark and the cue of a click cover the middle of a line.
        Aim::Segment(nth) => {
            let line = ends(world, nth);
            body::line_has_selection_color(world, line, chosen);
        }
        Aim::Length | Aim::LengthLine | Aim::LengthExtension => {
            let line = measured(world);
            length_dimension::has_selection_color(world, line, chosen);
        }
        Aim::PlanarLength => annotation::has_selection_color(world, PLANAR_LENGTH, chosen),
        _ => {
            let at = place(world, aim);
            pixel_has_selection_color(world, at, chosen);
        }
    }
}

/// The item below the pointer is green, also when it is selected. The pointer goes to an empty
/// place, except while a menu is open: the view then keeps the item of the menu, and a turn of the
/// view would close the menu.
fn leave_items(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("accessible widgets");
    if !nodes.iter().any(|node| node.role == "menu") {
        let at = place(world, Aim::Empty);
        world.hover_at(at).expect("move the pointer away");
    }
}

/// Look along the line of sight in which the middle of the first spatial line covers the left edge
/// of the planar rectangle, and click there.
///
/// # Example
/// `aim::click_crossing(world)`
pub(super) fn click_crossing(world: &mut BddWorld) {
    let [start, end] = ends(world, 0);
    let spatial = [0, 1, 2].map(|axis| (start[axis] + end[axis]) * 0.5);
    let planar = left_edge(world);
    let way = [0, 1, 2].map(|axis| spatial[axis] - planar[axis]);
    let length = way.iter().map(|part| part * part).sum::<f64>().sqrt();
    let eye = [0, 1, 2].map(|axis| planar[axis] + way[axis] / length * SIGHT);
    set_camera_view(world, eye, planar, "aim-crossing");
    let at = viewport_offset(world, 0, 0);
    world.click_at(at).expect("click the crossing");
}

/// A place on the leftmost line of the planar sketch, away from its middle.
fn left_edge(world: &BddWorld) -> Space {
    let client = world.client().expect("wire client");
    let args = SketchArgs { sketch_index: 0 };
    let rows = client.sketch().entities(&args).expect("sketch.entities");
    let rows = rows.entities.unwrap_or_default();
    let lines = rows.iter().filter(|row| row.kind == "line");
    let middles = lines.filter_map(|row| {
        let points: Vec<&Vec<f64>> = row.points.iter().flatten().flatten().collect();
        let [a, b, ..] = points.as_slice() else {
            return None;
        };
        Some([a[0] * 0.4 + b[0] * 0.6, a[1] * 0.4 + b[1] * 0.6])
    });
    let left = middles.min_by(|a, b| a[0].total_cmp(&b[0]));
    let [x, y] = left.unwrap_or_else(|| panic!("planar sketch: expected a line in {rows:?}"));
    [x, y, 0.0]
}

/// The view has the oblique direction.
///
/// # Example
/// `aim::is_framed(world)`
pub(super) fn is_framed(world: &BddWorld) -> bool {
    let camera = world.client().expect("wire client").view().camera();
    let eye = camera.expect("view.getCamera").eye;
    let eye = [eye.x, eye.y, eye.z];
    let near_line = menu_view::near_eye(world);
    let mut known = [NEAR_EYE, FAR_EYE, ARC_EYE].into_iter().chain(near_line);
    known.any(|known| is_same(eye, known))
}

/// Turn the view to the oblique direction. A view that has it stays, because a new view can close
/// an open menu.
fn frame(world: &mut BddWorld) {
    if is_framed(world) {
        return;
    }
    if has_arc(world) {
        set_camera_view(world, ARC_EYE, ARC_TARGET, "aim-oblique");
        return;
    }
    set_camera_view(world, NEAR_EYE, TARGET, "aim-oblique");
    if !has_only_lines(world) || !shows_all_lines(world) {
        set_camera_view(world, FAR_EYE, TARGET, "aim-oblique");
    }
}

fn has_arc(world: &BddWorld) -> bool {
    let rows = sketch3d_entities(world, active_sketch3d_index(world));
    rows.iter().any(|row| row.kind == "arc")
}

fn line_count(world: &BddWorld) -> usize {
    let rows = sketch3d_entities(world, active_sketch3d_index(world));
    rows.iter().filter(|row| row.kind == "line").count()
}

/// Each line of the 3D sketch is in the free part of the view, away from the panels.
fn shows_all_lines(world: &BddWorld) -> bool {
    let count = line_count(world);
    let middle = viewport_offset(world, 0, 0);
    let is_free = |[x, y]: [i16; 2]| {
        (x - middle[0]).abs() < FREE_HALF[0] && (y - middle[1]).abs() < FREE_HALF[1]
    };
    let mut places = (0..count).flat_map(|nth| ends(world, nth));
    places.all(|at| is_free(pixel_of(world, at)))
}

fn is_same(one: Space, other: Space) -> bool {
    one.iter()
        .zip(other)
        .all(|(one, other)| (one - other).abs() < 1e-6)
}

/// The document has no planar sketch, and the 3D sketch has only lines and their points.
fn has_only_lines(world: &BddWorld) -> bool {
    let rows = sketch3d_entities(world, active_sketch3d_index(world));
    let is_line = |kind: &str| ["line", "point"].contains(&kind);
    !has_planar_sketch(world) && rows.iter().all(|row| is_line(&row.kind))
}

fn has_planar_sketch(world: &BddWorld) -> bool {
    let planar = world.client().expect("wire client").sketch().list();
    let planar = planar.expect("sketch.list").sketches;
    !planar.unwrap_or_default().is_empty()
}

/// The places of the 3D sketch that the menu of a click on an empty place must not cover. A planar
/// sketch is on the left, thus the menu is then on the right for each of them.
fn menu_items(world: &BddWorld) -> Vec<Space> {
    if has_planar_sketch(world) {
        return Vec::new();
    }
    let rows = sketch3d_entities(world, active_sketch3d_index(world));
    let points = rows.iter().flat_map(|row| row.points.iter().flatten());
    let points = points.flatten();
    points
        .filter_map(|at| at.as_slice().try_into().ok())
        .collect()
}

fn place(world: &mut BddWorld, aim: Aim) -> [i16; 2] {
    frame(world);
    match aim {
        Aim::Segment(nth) => entity(world, "line", nth),
        Aim::Arc => entity(world, "arc", 0),
        Aim::Spline => entity(world, "controlPointSpline", 0),
        Aim::Joint => {
            let [start, _] = ends(world, 1);
            pixel_of(world, start)
        }
        Aim::ArcCenter => {
            let [center] = first_points(world, "arc", 0);
            pixel_of(world, center)
        }
        Aim::Point => newest_point(world),
        Aim::Length => length_dimension::text(world),
        Aim::LengthLine => length_dimension::on_line(world, measured(world)),
        Aim::LengthExtension => length_dimension::on_extension(world, measured(world)),
        Aim::Mark(index) => marks::place(world, index),
        Aim::Planar([x, y]) => pixel_of(world, [x, y, 0.0]),
        Aim::PlanarCircle(radius) => pixel_of(world, on_circle(radius, CIRCLE_CLICK)),
        Aim::PlanarLength => annotation::place(world, PLANAR_LENGTH),
        Aim::Empty => menu_view::empty_place(world, &menu_items(world)),
    }
}

/// A place on a circle around the origin of the XY plane, `angle` degrees from the X axis.
fn on_circle(radius: f64, angle: f64) -> Space {
    let (sine, cosine) = angle.to_radians().sin_cos();
    [radius * cosine, radius * sine, 0.0]
}

/// The start, the middle, and the end of the first arc.
fn arc_marks(world: &BddWorld) -> [Space; 3] {
    let [_, start, end] = first_points(world, "arc", 0);
    [start, nth_entity_click_target(world, "arc", 0), end]
}

/// A place on the first arc between two of its places: `part` is 0 at the first one.
fn on_arc(world: &BddWorld, [from, to]: [Space; 2], part: f64) -> Space {
    let [center] = first_points(world, "arc", 0);
    arc_place([center, from, to], part)
}

/// A place on the chord between two places of an arc, moved to the radius of the arc.
fn arc_place([center, from, to]: [Space; 3], part: f64) -> Space {
    let side = [0, 1, 2].map(|i| from[i] + (to[i] - from[i]) * part - center[i]);
    let length = |way: Space| way.iter().map(|side| side * side).sum::<f64>().sqrt();
    let radius = length([0, 1, 2].map(|i| from[i] - center[i]));
    [0, 1, 2].map(|i| center[i] + side[i] * radius / length(side))
}

fn entity(world: &BddWorld, kind: &str, nth: usize) -> [i16; 2] {
    pixel_of(world, nth_entity_click_target(world, kind, nth))
}

fn newest_point(world: &BddWorld) -> [i16; 2] {
    let rows = sketch3d_entities(world, active_sketch3d_index(world));
    let count = rows.iter().filter(|row| row.kind == "point").count();
    let last = count.checked_sub(1).expect("a point in the 3D sketch");
    entity(world, "point", last)
}

fn ends(world: &BddWorld, nth: usize) -> [Space; 2] {
    first_points(world, "line", nth)
}

/// The first points of an entity.
fn first_points<const N: usize>(world: &BddWorld, kind: &str, nth: usize) -> [Space; N] {
    let rows = sketch3d_entities(world, active_sketch3d_index(world));
    let row = rows.iter().filter(|row| row.kind == kind).nth(nth);
    let row = row.unwrap_or_else(|| panic!("{kind} {nth}: expected it in {rows:?}"));
    let points = row.points.iter().flatten().flatten();
    let points: Vec<Space> = points
        .filter_map(|at| at.as_slice().try_into().ok())
        .collect();
    let first = points.first_chunk();
    *first.unwrap_or_else(|| panic!("{kind} {nth}: expected {N} points, got {points:?}"))
}

/// The ends of the first line, which has the length dimension, in the view.
fn measured(world: &BddWorld) -> [[i16; 2]; 2] {
    ends(world, 0).map(|at| pixel_of(world, at))
}

#[cfg(test)]
mod tests {
    use super::{FAR_EYE, NEAR_EYE, arc_place, is_same, on_circle};

    #[test]
    fn a_direction_on_the_circle_starts_at_the_x_axis() {
        assert!(is_same(on_circle(2.0, 0.0), [2.0, 0.0, 0.0]));
        assert!(is_same(on_circle(2.0, 90.0), [0.0, 2.0, 0.0]));
    }

    #[test]
    fn a_place_on_the_arc_has_the_radius_of_the_arc() {
        let arc = [[0.0; 3], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]];
        let half = 2.0_f64.sqrt();
        assert!(is_same(arc_place(arc, 0.0), arc[1]) && is_same(arc_place(arc, 1.0), arc[2]));
        assert!(is_same(arc_place(arc, 0.5), [half, half, 0.0]));
    }

    #[test]
    fn each_view_is_known_again() {
        assert!(is_same(NEAR_EYE, NEAR_EYE) && !is_same(NEAR_EYE, FAR_EYE));
    }
}
