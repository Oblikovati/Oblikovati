// SPDX-License-Identifier: GPL-2.0-only
//! The color of an item at a place that no open menu covers (#4430).

use crate::a11y::A11yNode;
use crate::steps::camera_view::Pixel;
use crate::steps::sketch::pick::dimension::more_places;
use crate::steps::sketch::pick::ink::pixel_has_selection_color;
use crate::steps::sketch::pick::shapes::{ScreenSketch, Segment, along, distance, part_of};
use crate::steps::sketch::pick::{Target, hover, locate, rounded, screen_sketch};
use crate::steps::sketch::splines_ellipse_group::ellipse_pick::{covered_areas, is_covered};
use crate::world::BddWorld;

/// A check looks at an area of 5 pixels around its place; the edge of the view must not be in it.
const EDGE: i16 = 3;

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

/// A place of `target` in the view that no menu and no cue covers. The picture shows only the menu
/// at a covered place, and the ribbon above the view, thus a check there tells nothing about the
/// sketch (#4430).
fn visible_place(world: &BddWorld, target: Target) -> [i16; 2] {
    first_visible(target, &places_on(world, target), &VisibleArea::of(world))
}

fn first_visible(target: Target, places: &[[i16; 2]], area: &VisibleArea) -> [i16; 2] {
    let seen = places.iter().find(|at| area.shows(**at));
    *seen.unwrap_or_else(|| {
        panic!("{target:?}: expected a part that no menu covers in the view, got {places:?} in {area:?}")
    })
}

/// The part of the window that shows the sketch at this moment.
#[derive(Debug)]
pub struct VisibleArea {
    /// The left, the top, the right, and the bottom of the view.
    view: [i16; 4],
    /// The menu and the cue of the last click.
    covers: Vec<[i16; 4]>,
}

impl VisibleArea {
    /// The view is between the ribbon and the status bar.
    ///
    /// # Example
    /// `VisibleArea::of(world).shows([700, 300])`
    pub fn of(world: &BddWorld) -> Self {
        let nodes = world.query_widgets().expect("query widgets");
        let [left, top, width, height] = world.window_bounds().expect("bounds of the window");
        let bounds = |is_it: fn(&A11yNode) -> bool| nodes.iter().find(|n| is_it(n))?.bounds;
        // A ribbon at a side of the window is higher than it is wide, and is not above the view.
        let ribbon = bounds(|node| node.name == "Ribbon").filter(|[_, _, w, h]| w > h);
        let status = bounds(|node| node.role == "status bar");
        Self {
            view: [
                left,
                ribbon.map_or(top, |[_, y, _, h]| y + h),
                left + width,
                status.map_or(top + height, |[_, y, _, _]| y),
            ],
            covers: covered_areas(world),
        }
    }

    /// The view shows the sketch at this pixel.
    ///
    /// # Example
    /// `VisibleArea::of(world).shows([700, 300])`
    pub fn shows(&self, at: [i16; 2]) -> bool {
        let [left, top, right, bottom] = self.view;
        let is_in = |at: i16, from: i16, to: i16| (from + EDGE..=to - EDGE).contains(&at);
        is_in(at[0], left, right) && is_in(at[1], top, bottom) && !is_covered(&self.covers, at)
    }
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

#[cfg(test)]
mod tests {
    use super::{EDGE, Target, VisibleArea, first_visible};

    const TOP: i16 = 239;

    fn area() -> VisibleArea {
        VisibleArea {
            view: [240, TOP, 1680, 966],
            covers: vec![[976, 349, 441, 445]],
        }
    }

    #[test]
    fn a_place_above_the_view_is_ignored() {
        let places = [[1155, 236], [1155, TOP + EDGE - 1], [1307, 326]];
        assert_eq!(
            first_visible(Target::CirclePerimeter, &places, &area()),
            [1307, 326]
        );
    }

    #[test]
    fn a_place_at_the_margin_is_accepted() {
        assert!(area().shows([1155, TOP + EDGE]) && area().shows([1155, 966 - EDGE]));
        assert!(area().shows([240 + EDGE, 300]) && area().shows([1680 - EDGE, 300]));
        assert!(!area().shows([1155, 966 - EDGE + 1]) && !area().shows([1100, 500]));
    }

    #[test]
    #[should_panic(expected = "CirclePerimeter: expected a part that no menu covers in the view")]
    fn a_target_without_a_visible_place_stops_with_a_text() {
        first_visible(
            Target::CirclePerimeter,
            &[[1155, 236], [1100, 500]],
            &area(),
        );
    }
}
