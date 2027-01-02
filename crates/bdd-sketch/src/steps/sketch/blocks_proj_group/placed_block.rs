// SPDX-License-Identifier: GPL-2.0-only
//! The placed blocks of the open sketch in the live window (#4430): their places, their rows, and
//! the look of their curves. The contract does not give the curves of a block, thus the steps know
//! the shape of `Block1` in the fixtures.

use super::super::{
    format_text_group::curve_format::{PATTERN_TIME, drawn_share},
    pick::{self, Target},
    shared::active_sketch_index,
    view_colors::{self, Color},
};
use crate::{
    steps::{expect, shell::browser_tree::tree},
    wait::wait_for,
    world::BddWorld,
};
use oblikovati_api::wire::SketchArgs;
use std::time::Duration;

pub(super) type Place = [f64; 2];

const PLACE_TIME: Duration = Duration::from_secs(3);
/// A placed block is at a place when it is nearer than this, in centimeters.
const SAME_PLACE: f64 = 1e-6;
/// The menu and the cue of a click do not cover a block at this distance from its corner.
const FREE_BELOW: f64 = 2.5;
/// Samples along one side.
const SAMPLES: usize = 200;
/// The part of a side that the corners do not cover.
const SIDE_PART: [f64; 2] = [0.1, 0.9];
/// A broken line has at least this part of gaps, and it is not fully hidden.
const BROKEN_SHARE: std::ops::Range<f64> = 0.3..0.93;
const CONTINUOUS_SHARE: f64 = 0.95;

/// The places of the blocks in the order of their creation.
///
/// # Example
/// `placed_block::origins(world)`
pub(super) fn origins(world: &BddWorld) -> Vec<Place> {
    let sketch_index = active_sketch_index(world);
    let client = world.client().expect("wire client");
    let listed = client
        .sketch()
        .block_instances(&SketchArgs { sketch_index });
    let blocks = listed.expect("sketch.blockInstances").instances;
    let places = blocks.unwrap_or_default().into_iter().map(|block| {
        let place = block.position.unwrap_or_default();
        Place::try_from(place.as_slice()).expect("two coordinates")
    });
    places.collect()
}

/// The color of the definition `Block1`, and the one of its first placed block.
///
/// # Example
/// `placed_block::has_colors(world, Some(view_colors::CYAN), None)`
pub(super) fn has_colors(world: &BddWorld, definition: Option<Color>, placed: Option<Color>) {
    let sketch_index = active_sketch_index(world);
    let client = world.client().expect("wire client");
    let definitions = client.sketch().block_definitions();
    let definitions = definitions.expect("sketch.blockDefinitions").definitions;
    let blocks = client
        .sketch()
        .block_instances(&SketchArgs { sketch_index });
    let blocks = blocks.expect("sketch.blockInstances").instances;
    let found = (
        definitions
            .iter()
            .flatten()
            .next()
            .map(|it| it.color.clone()),
        blocks.iter().flatten().next().map(|it| it.color.clone()),
    );
    let color = |it: Option<Option<Box<oblikovati_api::types::Color>>>| {
        it.expect("a block")
            .map(|color| [color.r, color.g, color.b])
    };
    assert_eq!((color(found.0), color(found.1)), (definition, placed));
}

/// The sketch has one block at each of `places`, in the order of the clicks.
///
/// # Example
/// `placed_block::are_at(world, &[[0.0, 0.0]])`
pub(super) fn are_at(world: &BddWorld, places: &[Place]) {
    are_near(world, places, SAME_PLACE);
}

/// The same for clicks on free places: a block is as near as one pixel to its click.
///
/// # Example
/// `placed_block::are_near(world, &[[8.0, 3.0]], 0.1)`
pub(super) fn are_near(world: &BddWorld, places: &[Place], distance: f64) {
    let mut found = Vec::new();
    let settled = wait_for(PLACE_TIME, || {
        found = origins(world);
        let fits = |(at, wanted): (&Place, &Place)| {
            (at[0] - wanted[0]).hypot(at[1] - wanted[1]) < distance
        };
        let all = found.len() == places.len() && found.iter().zip(places).all(fits);
        all.then_some(())
    });
    assert!(
        settled.is_some(),
        "placed blocks: expected them at {places:?}, got {found:?}"
    );
}

/// The rectangle of `Block1` and its circles, in centimeters from its insertion point.
pub(super) struct Shape {
    pub(super) corner: Place,
    pub(super) size: Place,
    pub(super) circles: &'static [(Place, f64)],
}

/// `Block1` of insert-block: the insertion point is the right bottom corner.
pub(super) const BLOCK_AT_CORNER: Shape = Shape {
    corner: [-10.0, 0.0],
    size: [10.0, 8.0],
    circles: &[([-6.5, 4.0], 0.7)],
};
/// `Block1` of the fixtures with one block.
pub(super) const ONE_CIRCLE: Shape = Shape {
    corner: [0.0, 0.0],
    size: [10.0, 8.0],
    circles: &[([5.0, 4.0], 1.0)],
};

impl Shape {
    /// One place on each side, then one on each circle. No origin axis goes through them.
    ///
    /// # Example
    /// `placed_block::ONE_CIRCLE.outline([0.0, 0.0])` has five places.
    pub(super) fn outline(&self, at: Place) -> Vec<Place> {
        let [x, y] = [at[0] + self.corner[0], at[1] + self.corner[1]];
        let [width, height] = self.size;
        let sides = [
            [x + width * 0.3, y + height],
            [x, y + height * 0.3],
            [x + width, y + height * 0.3],
        ];
        let circles = self.circles.iter();
        let tops = circles.map(|(center, radius)| [at[0] + center[0], at[1] + center[1] + radius]);
        sides.into_iter().chain(tops).collect()
    }

    fn top_side(&self, at: Place) -> [Place; 2] {
        let [x, y] = [at[0] + self.corner[0], at[1] + self.corner[1]];
        let [width, height] = self.size;
        SIDE_PART.map(|part| [x + width * part, y + height])
    }
}

/// Close the menus, and click a free place below the blocks: no item is the selection then.
///
/// # Example
/// `placed_block::clear_selection(world)`
pub(super) fn clear_selection(world: &mut BddWorld) {
    let places = origins(world);
    let lowest = places.iter().map(|at| at[1]).fold(0.0, f64::min);
    pick::click(world, Target::At([1.7, lowest - FREE_BELOW]));
    expect::selected(world, 0);
}

/// The view shows each of `places` in `color`.
///
/// # Example
/// `placed_block::places_show(world, &[[5.0, 8.0]], view_colors::RED)`
pub(super) fn places_show(world: &mut BddWorld, places: &[Place], color: Color) {
    for [x, y] in pick::pixels_at(world, places) {
        view_colors::area_shows(world, [x - 2, y - 2, 5, 5], color, true);
    }
}

/// The view shows each of `places` in the color of the selection, or none of them.
///
/// # Example
/// `placed_block::places_are_selected(world, &[[5.0, 8.0]], true)`
pub(super) fn places_are_selected(world: &mut BddWorld, places: &[Place], selected: bool) {
    for at in pick::pixels_at(world, places) {
        pick::pixel_has_selection_color(world, at, selected);
    }
}

/// The view shows a curve at each of `places`.
///
/// # Example
/// `placed_block::are_drawn(world, &[[5.0, 8.0]])`
pub(super) fn are_drawn(world: &mut BddWorld, places: &[Place]) {
    let pixels = pick::pixels_at(world, places);
    let drawn = wait_for(PATTERN_TIME, || {
        (drawn_share(world, &pixels) >= 1.0).then_some(())
    });
    assert!(
        drawn.is_some(),
        "view: expected a curve at each of {places:?}"
    );
}

/// The top side of the block at `at` is a broken line, or a continuous one.
///
/// # Example
/// `placed_block::top_is_broken(world, &placed_block::TWO_CIRCLES, [0.0, 0.0], true)`
pub(super) fn top_is_broken(world: &mut BddWorld, shape: &Shape, at: Place, broken: bool) {
    line_is_broken(world, shape.top_side(at), broken);
}

/// The view shows the straight line between two places as a broken line, or as a continuous one.
///
/// # Example
/// `placed_block::line_is_broken(world, [[0.0, 0.0], [4.0, 0.0]], true)`
pub(super) fn line_is_broken(world: &mut BddWorld, [from, to]: [Place; 2], broken: bool) {
    let sample = |index: usize| {
        let part = index as f64 / SAMPLES as f64;
        [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * part)
    };
    let places: Vec<Place> = (0..SAMPLES).map(sample).collect();
    let pixels = pick::pixels_at(world, &places);
    let mut share = 0.0;
    let settled = wait_for(PATTERN_TIME, || {
        share = drawn_share(world, &pixels);
        let fits = match broken {
            true => BROKEN_SHARE.contains(&share),
            false => share >= CONTINUOUS_SHARE,
        };
        fits.then_some(())
    });
    assert!(
        settled.is_some(),
        "line {from:?} {to:?}: expected broken = {broken}, but {share:.2} of it is drawn"
    );
}

/// Choose `choice` in the browser menu of the placed block `row`.
///
/// # Example
/// `placed_block::choose_in_menu(world, "Block1:1", "Explode")`
pub(super) fn choose_in_menu(world: &mut BddWorld, row: &str, choice: &str) {
    expect::browser_rows(world, &[row], true);
    tree::choose_in_menu(world, row, choice);
}

#[cfg(test)]
mod tests {
    use super::Shape;

    #[test]
    fn the_outline_has_places_on_the_sides_and_on_the_circles() {
        let shape = Shape {
            corner: [-10.0, 0.0],
            size: [10.0, 8.0],
            circles: &[([-6.5, 4.0], 0.7)],
        };
        let places = shape.outline([1.0, 1.0]);
        assert_eq!(places[0], [-6.0, 9.0]);
        assert_eq!(places[3], [-5.5, 5.7]);
        assert_eq!(shape.top_side([0.0, 0.0]), [[-9.0, 8.0], [-1.0, 8.0]]);
    }
}
