// SPDX-License-Identifier: GPL-2.0-only
//! Real clicks on an equation curve of a planar sketch, and the colors and the menus that the
//! window shows for it (#4430).

use crate::steps::expect;
use crate::steps::sketch::pick;
use crate::steps::sketch::pick::Target;
use crate::steps::sketch::shared_asserts::active_sketch_entities;
use crate::steps::sketch::splines_ellipse_group::ellipse_pick::{covered_areas, is_covered};
use crate::steps::sketch::splines_ellipse_group::equation_tool;
use crate::wait::wait_for;
use crate::world::BddWorld;
use std::time::Duration;

pub type Place = [f64; 2];

/// A part of the curve where no other geometry of the scenarios is.
pub const BODY: f64 = 0.8;

/// More parts for the colors: a menu can cover some of them, but not all.
pub const PARTS: [f64; 17] = [
    0.06, 0.1, 0.15, 0.2, 0.25, 0.3, 0.35, 0.4, 0.45, 0.55, 0.6, 0.65, 0.7, 0.75, 0.8, 0.86, 0.92,
];

pub const FORMAT_TIME: Duration = Duration::from_millis(2000);

/// The number in the text of the linear dimension.
pub const SIZE: &str = "10";

pub fn part_of(world: &BddWorld, part: f64) -> Place {
    let [start, end] = equation_tool::ends(world);
    [0, 1].map(|axis| start[axis] + (end[axis] - start[axis]) * part)
}

/// A place on the curve, away from its ends.
///
/// # Example
/// `pick::click(world, equation_pick::body(world))`
pub fn body(world: &BddWorld) -> Target {
    Target::At(part_of(world, BODY))
}

/// The end of the curve at t=1.
///
/// # Example
/// `pick::click(world, equation_pick::end(world))`
pub fn end(world: &BddWorld) -> Target {
    Target::At(equation_tool::ends(world)[1])
}

/// Each visible part of the curve has the color of the selection, or none has it.
///
/// # Example
/// `equation_pick::has_selection_color(world, true)`
pub fn has_selection_color(world: &mut BddWorld, chosen: bool) {
    // A curve below the pointer is green, also when it is selected.
    pick::hover(world, Target::Empty);
    let areas = covered_areas(world);
    let places = PARTS.map(|part| part_of(world, part)).into_iter();
    let free = places.filter(|at| !is_covered(&areas, pick::pixel_at(world, *at)));
    let free: Vec<Place> = free.collect();
    assert!(
        !free.is_empty(),
        "equation curve: the menu areas {areas:?} cover all of {PARTS:?}"
    );
    for at in free {
        pick::has_selection_color(world, at, chosen);
    }
}

/// A dashed curve has the color of the selection at some of its parts: a part can be in a gap.
///
/// # Example
/// `equation_pick::dashes_are_selected(world)`
pub fn dashes_are_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    pick::hover(world, Target::Empty);
    let selected = PARTS.iter().any(|part| {
        let at = pick::pixel_at(world, part_of(world, *part));
        pick::pixel_is_selected(world, at)
    });
    assert!(
        selected,
        "construction curve: expected the selection color at some of {PARTS:?}"
    );
}

/// The curve is the only selected object, and it has the color of the selection.
///
/// # Example
/// `equation_pick::is_only_selection(world)`
pub fn is_only_selection(world: &mut BddWorld) {
    expect::selected(world, 1);
    has_selection_color(world, true);
}

/// The equation curve has the construction format, or it has the ordinary one.
///
/// # Example
/// `equation_pick::is_construction(world, true)`
pub fn is_construction(world: &BddWorld, wanted: bool) {
    let found = || {
        let rows = active_sketch_entities(world);
        let curve = rows.into_iter().find(|row| row.kind == "equationCurve");
        curve
            .expect("sketch: expected an equation curve")
            .construction
    };
    let settled = wait_for(FORMAT_TIME, || (found() == wanted).then_some(()));
    assert!(
        settled.is_some(),
        "equation curve: expected construction = {wanted}"
    );
}
