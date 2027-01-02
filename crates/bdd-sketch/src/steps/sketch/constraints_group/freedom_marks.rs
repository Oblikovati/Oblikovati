// SPDX-License-Identifier: GPL-2.0-only
//! The red marks of the degrees of freedom in the live window, and their menu (#4430).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::annotation;
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::shared_asserts::{active_sketch_entities, entity_points_cm};
use crate::steps::sketch::view_colors::{self, Color};
use crate::{
    steps::drawing::frame_probe::{capture_place, rgb_at},
    wait::wait_for,
    world::BddWorld,
};
use oblikovati_api::wire::SketchEntityInfo;
use std::time::Duration;

type Place = [f64; 2];

pub(super) const SHOW: &str = "Show All Degrees of Freedom";
pub(super) const HIDE: &str = "Hide All Degrees of Freedom";
/// The red of the marks in each theme.
const MARK: Color = [229, 36, 36];
/// A mark is not larger than this on each side of its place, in pixels.
const REACH: i16 = 14;
/// An arrow has more red pixels than this. The red line of an axis across the area has fewer.
const MARK_PIXELS: usize = 40;
const MARK_TIME: Duration = Duration::from_secs(3);
/// The contract word for geometry that the relations keep in its place.
const FIXED: &str = "fixed";

/// Open the menu of an empty place.
///
/// # Example
/// `freedom_marks::open_menu(world)`
pub(super) fn open_menu(world: &mut BddWorld) {
    pick::right_click(world, Target::Empty);
    expect::menu_open(world, true);
}

/// Open the menu of an empty place, and choose `row`.
///
/// # Example
/// `freedom_marks::choose(world, freedom_marks::SHOW)`
pub(super) fn choose(world: &mut BddWorld, row: &str) {
    open_menu(world);
    annotation::choose_row(world, row);
}

/// The menu of an empty place has `row`. Close it again.
///
/// # Example
/// `freedom_marks::is_offered(world, freedom_marks::SHOW)`
pub(super) fn is_offered(world: &mut BddWorld, row: &str) {
    open_menu(world);
    expect::text_shown(world, &[row]);
    common::tap_key_step(world, "Escape");
    expect::menu_open(world, false);
}

/// Each corner and the middle of each side of the rectangle have a red mark, or they have none.
///
/// # Example
/// `freedom_marks::are_on_rectangle(world, true)`
pub(super) fn are_on_rectangle(world: &mut BddWorld, shown: bool) {
    let rows = active_sketch_entities(world);
    let sides = rows.iter().filter(|row| row.kind == "line");
    let places: Vec<Place> = sides.flat_map(|row| [ends(row)[0], middle(row)]).collect();
    assert_eq!(places.len(), 8, "corners and middles of four sides");
    are_at(world, &places, shown);
}

/// Each point that can move and the middle of a line that can turn have a red mark, or they have
/// none.
///
/// # Example
/// `freedom_marks::are_on_free_geometry(world, true)`
pub(super) fn are_on_free_geometry(world: &mut BddWorld, shown: bool) {
    let rows = active_sketch_entities(world);
    let free = || rows.iter().filter(|row| row.moveable_status != FIXED);
    let points = free().filter(|row| row.kind == "point");
    let mut places: Vec<Place> = points.map(|row| entity_points_cm(row)[0]).collect();
    let turning = free()
        .filter(|row| row.kind == "line")
        .find(|row| is_oblique(row));
    places.push(middle(turning.unwrap_or_else(|| {
        panic!("sketch: expected an oblique free line, got {rows:?}")
    })));
    are_at(world, &places, shown);
}

/// The middle of the window has no red mark.
///
/// # Example
/// `freedom_marks::are_nowhere(world)`
pub(super) fn are_nowhere(world: &mut BddWorld) {
    let place = view_colors::middle(world);
    let red = red_pixels(world, place);
    // The line of an axis is one pixel wide and can cross the complete view.
    let line = usize::try_from(place[2].max(place[3])).expect("size of the view");
    assert!(
        red <= line,
        "view: expected no freedom mark, got {red} red pixels"
    );
}

fn are_at(world: &mut BddWorld, places: &[Place], shown: bool) {
    pick::look_at_sketch(world);
    pick::hover(world, Target::Empty);
    for [x, y] in pick::pixels_at(world, places) {
        let around = [x - REACH, y - REACH, 2 * REACH, 2 * REACH];
        let mut red = 0;
        let settled = wait_for(MARK_TIME, || {
            red = red_pixels(world, around);
            ((red >= MARK_PIXELS) == shown).then_some(())
        });
        assert!(
            settled.is_some(),
            "mark at the pixel [{x}, {y}]: expected shown = {shown}, got {red} red pixels"
        );
    }
}

fn red_pixels(world: &mut BddWorld, place: [i16; 4]) -> usize {
    let (picture, [left, top, width, height]) = capture_place(world, place);
    let points = (top..top + height).flat_map(|y| (left..left + width).map(move |x| [x, y]));
    let colors = points.filter_map(|[x, y]| rgb_at(&picture, x, y));
    colors
        .filter(|color| view_colors::is_near(*color, MARK))
        .count()
}

fn ends(line: &SketchEntityInfo) -> [Place; 2] {
    let points = entity_points_cm(line);
    [points[0], points[1]]
}

fn middle(line: &SketchEntityInfo) -> Place {
    let [from, to] = ends(line);
    [0, 1].map(|axis| (from[axis] + to[axis]) * 0.5)
}

/// A line with a Horizontal or a Vertical relation cannot turn.
fn is_oblique(line: &SketchEntityInfo) -> bool {
    let [from, to] = ends(line);
    [0, 1]
        .iter()
        .all(|axis| (from[*axis] - to[*axis]).abs() > 1.0e-3)
}

/// A mark of a relation is in the view.
///
/// # Example
/// `freedom_marks::relation_marks_remain(world)`
pub(super) fn relation_marks_remain(world: &BddWorld) {
    let nodes = world.query_widgets().expect("query widgets");
    let is_mark = |name: &str| name.ends_with(" constraint");
    let has_mark = nodes
        .iter()
        .any(|node| node.role == "button" && is_mark(&node.name));
    assert!(has_mark, "marks: expected a relation mark in the view");
}
