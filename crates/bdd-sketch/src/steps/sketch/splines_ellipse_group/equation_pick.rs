// SPDX-License-Identifier: GPL-2.0-only
//! Real clicks on an equation curve of a planar sketch, and the colors and the menus that the
//! window shows for it (#4430).

use super::super::{
    dimensions_group::annotation,
    format_text_group::curve_format,
    pick::{self, Target},
};
use super::{
    ellipse_pick::{covered_areas, is_covered},
    equation_tool,
};
use crate::{steps::expect, world::BddWorld};
pub(crate) use oblikovati_bdd_core::steps::sketch::splines_ellipse_group::equation_pick::{
    BODY, PARTS, SIZE, body, end, has_selection_color, is_construction, is_only_selection, part_of,
};

pub(super) const RELATION: &str = "Parallel constraint";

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

/// The place of the end at t=1 has the color of the selection.
///
/// # Example
/// `equation_pick::end_is_selected(world)`
pub(super) fn end_is_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    pick::hover(world, Target::Empty);
    let at = equation_tool::ends(world)[1];
    if !is_covered(&covered_areas(world), pick::pixel_at(world, at)) {
        pick::has_selection_color(world, at, true);
    }
}

/// The curve is below the pointer, and its free parts are green.
///
/// # Example
/// `equation_pick::is_below_pointer(world)`
pub(super) fn is_below_pointer(world: &mut BddWorld) {
    let areas = covered_areas(world);
    let pixels = PARTS.map(|part| pick::pixel_at(world, part_of(world, part)));
    let free: Vec<_> = pixels
        .into_iter()
        .filter(|at| !is_covered(&areas, *at))
        .collect();
    assert!(
        !free.is_empty(),
        "equation curve: {areas:?} cover all of {pixels:?}"
    );
    for at in free {
        pick::pixel_is_green(world, at);
    }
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
