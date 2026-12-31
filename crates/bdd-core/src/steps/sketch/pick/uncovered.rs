// SPDX-License-Identifier: GPL-2.0-only
//! The color of an item at a place that no open menu covers (#4430).

use crate::steps::camera_view::Pixel;
use crate::steps::sketch::menu_covers;
use crate::steps::sketch::pick::dimension::more_places;
use crate::steps::sketch::pick::ink::pixel_has_selection_color;
use crate::steps::sketch::pick::shapes::{ScreenSketch, Segment, along, distance, part_of};
use crate::steps::sketch::pick::{Target, hover, locate, rounded, screen_sketch};
use crate::steps::sketch::splines_ellipse_group::ellipse_pick::covered_areas;
use crate::world::BddWorld;

/// Parts of a line that a check can use when a menu covers its usual place. The ends come last,
/// because a different curve starts there.
const PARTS: [f64; 9] = [0.15, 0.35, 0.6, 0.7, 0.85, 0.93, 0.06, 0.03, 0.97];

/// The view shows the curve or the point `target` in the color of the selection, or in another one.
/// The pointer goes to an empty place first, because it changes the color below it.
///
/// # Example
/// `pick::target_has_selection_color(world, Target::Edge(Side::Top), true)`
pub fn target_has_selection_color(world: &mut BddWorld, target: Target, chosen: bool) {
    let at = visible_place(world, target);
    hover(world, Target::Empty);
    pixel_has_selection_color(world, at, chosen);
}

/// A place of `target` that no menu and no cue covers. The picture shows only the menu at a covered
/// place, thus a check there tells nothing about the sketch (#4430).
fn visible_place(world: &BddWorld, target: Target) -> [i16; 2] {
    let places = places_on(world, target);
    let seen = places.iter().find(|at| !menu_covers(world, **at));
    let hidden = || format!("{places:?} below {:?}", covered_areas(world));
    *seen.unwrap_or_else(|| {
        let hidden = hidden();
        panic!("{target:?}: expected a part that no menu covers, got {hidden}")
    })
}

/// The usual place of `target`, and then more places on the same item.
///
/// # Example
/// `pick::places_on(world, Target::CirclePerimeter)`
pub fn places_on(world: &BddWorld, target: Target) -> Vec<[i16; 2]> {
    let usual = locate(world, target);
    let (shapes, view) = screen_sketch(world);
    let line = match target {
        Target::Edge(side) => shapes.edge_line(side),
        Target::Line => shapes.loose_line(),
        _ => Err(String::new()),
    };
    let more = match (line, target) {
        (Ok(line), _) => on_line(line),
        (_, Target::CirclePerimeter) => around_circle(&shapes),
        (_, Target::Arc) => shapes.arc_near_start().into_iter().collect(),
        _ => more_places(world, (&shapes, &view), target),
    };
    let more = more.into_iter().map(rounded);
    std::iter::once(usual).chain(more).collect()
}

fn on_line(line: Segment) -> Vec<Pixel> {
    PARTS.map(|part| part_of(line, part)).into()
}

fn around_circle(shapes: &ScreenSketch) -> Vec<Pixel> {
    let Some([center, edge]) = shapes.circles.first() else {
        return Vec::new();
    };
    let radius = distance(*center, *edge);
    let turns = (0..12).map(|step| f64::from(step) * std::f64::consts::TAU / 12.0 + 0.2);
    turns.map(|turn| along(*center, turn, radius)).collect()
}
