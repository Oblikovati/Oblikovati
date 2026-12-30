// SPDX-License-Identifier: GPL-2.0-only
//! Real clicks on an equation curve of a planar sketch, and the colors and the menus that the
//! window shows for it (#4430).

use super::super::{
    dimensions_group::annotation,
    format_text_group::curve_format,
    pick::{self, Target},
    shared_asserts::active_sketch_entities,
};
use super::{
    ellipse_pick::{covered_areas, is_covered},
    equation_tool,
};
use crate::{steps::expect, wait::wait_for, world::BddWorld};
use std::time::Duration;

type Place = [f64; 2];

/// A part of the curve where no other geometry of the scenarios is.
const BODY: f64 = 0.8;
/// More parts for the colors: a menu can cover some of them, but not all.
const PARTS: [f64; 15] = [
    0.15, 0.2, 0.25, 0.3, 0.35, 0.4, 0.45, 0.55, 0.6, 0.65, 0.7, 0.75, 0.8, 0.86, 0.92,
];
const FORMAT_TIME: Duration = Duration::from_millis(2000);
pub(super) const RELATION: &str = "Parallel constraint";
/// The number in the text of the linear dimension.
pub(super) const SIZE: &str = "10";

fn part_of(world: &BddWorld, part: f64) -> Place {
    let [start, end] = equation_tool::ends(world);
    [0, 1].map(|axis| start[axis] + (end[axis] - start[axis]) * part)
}

/// Look at the sketch with nothing selected and no command.
///
/// # Example
/// `equation_pick::ready(world)`
pub(super) fn ready(world: &mut BddWorld) {
    pick::look_at_curves(world);
    annotation::escape(world, 1);
    expect::status(world, &["Ready"]);
    expect::selected(world, 0);
}

/// A place on the curve, away from its ends.
///
/// # Example
/// `pick::click(world, equation_pick::body(world))`
pub(super) fn body(world: &BddWorld) -> Target {
    Target::At(part_of(world, BODY))
}

/// The end of the curve at t=1.
///
/// # Example
/// `pick::click(world, equation_pick::end(world))`
pub(super) fn end(world: &BddWorld) -> Target {
    Target::At(equation_tool::ends(world)[1])
}

/// Click the curve; it is the only selected object.
///
/// # Example
/// `equation_pick::select(world)`
pub(super) fn select(world: &mut BddWorld) {
    let at = body(world);
    pick::click(world, at);
    is_only_selection(world);
}

/// Click the end of the curve and choose `kind` in the list of candidates.
///
/// # Example
/// `equation_pick::choose_at_end(world, "Point")`
pub(super) fn choose_at_end(world: &mut BddWorld, kind: &str) {
    let at = end(world);
    pick::click(world, at);
    pick::chooser_open(world);
    pick::choose_candidate(world, kind, 0);
    expect::selected(world, 1);
}

/// Choose the equation curve in a list with two rows "Curve". The names of the rows are equal, thus
/// the user looks at the color of the curve, and chooses the other row when it is not this one.
///
/// # Example
/// `equation_pick::choose_of_two(world, crossing)`
pub(super) fn choose_of_two(world: &mut BddWorld, crossing: Target) {
    pick::choose_candidate(world, "Curve", 0);
    expect::selected(world, 1);
    pick::hover(world, Target::Empty);
    let at = pick::pixel_at(world, part_of(world, BODY));
    if !pick::pixel_is_selected(world, at) {
        pick::click(world, crossing);
        pick::chooser_open(world);
        pick::choose_candidate(world, "Curve", 1);
    }
}

/// Each visible part of the curve has the color of the selection, or none has it.
///
/// # Example
/// `equation_pick::has_selection_color(world, true)`
pub(super) fn has_selection_color(world: &mut BddWorld, chosen: bool) {
    // The curve below the pointer has the same color as a selected curve.
    if !chosen {
        pick::hover(world, Target::Empty);
    }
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
pub(super) fn dashes_are_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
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
pub(super) fn is_only_selection(world: &mut BddWorld) {
    expect::selected(world, 1);
    has_selection_color(world, true);
}

/// The place of the end at t=1 has the color of the selection.
///
/// # Example
/// `equation_pick::end_is_selected(world)`
pub(super) fn end_is_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    let at = equation_tool::ends(world)[1];
    if !is_covered(&covered_areas(world), pick::pixel_at(world, at)) {
        pick::has_selection_color(world, at, true);
    }
}

/// The equation curve has the construction format, or it has the ordinary one.
///
/// # Example
/// `equation_pick::is_construction(world, true)`
pub(super) fn is_construction(world: &BddWorld, wanted: bool) {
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

/// Open the menu of the curve and choose Construction. The curve stays at its place.
///
/// # Example
/// `equation_pick::switch_construction(world)`
pub(super) fn switch_construction(world: &mut BddWorld) {
    let at = body(world);
    curve_format::open_menu(world, at);
    curve_format::choose_row(world, "Construction");
}
