// SPDX-License-Identifier: GPL-2.0-only
//! The planar side of the steps that a 2D and a 3D sketch share (#4430). The steps of the 3D sketch
//! call it when the open sketch is planar.

use crate::steps::expect;
use crate::steps::sketch::menu_covers;
use crate::steps::sketch::pick::dimension::dimension_bounds;
use crate::steps::sketch::pick::uncovered::target_has_selection_color;
use crate::steps::sketch::pick::{
    Side, Target, area_has_selection_color, chooser_open, click, hover, look_at_sketch, rounded,
};
use crate::steps::sketch::trace;
use crate::wait::wait_for;
use crate::world::BddWorld;
use std::time::Duration;

const SETTLE_TIME: Duration = Duration::from_secs(2);

/// Click the place where a branch line starts on a side of the rectangle, and open the list.
///
/// # Example
/// `planar::open_junction_list(world)`
pub fn open_junction_list(world: &mut BddWorld) {
    look_at_sketch(world);
    click(world, Target::Junction);
    chooser_open(world);
}

/// Click `target` in a view that shows the complete sketch.
///
/// # Example
/// `planar::click_part(world, Target::DimensionExtension)`
pub fn click_part(world: &mut BddWorld, target: Target) {
    look_at_sketch(world);
    click(world, target);
}

/// Click a free place, thus nothing is selected.
///
/// # Example
/// `planar::clear_selection(world)`
pub fn clear_selection(world: &mut BddWorld) {
    click(world, Target::Empty);
    expect::selected(world, 0);
}

/// The first dimension is the only selected object, and its text, its line, and its left extension
/// line have the color of the selection.
///
/// # Example
/// `planar::dimension_is_selected(world)`
pub fn dimension_is_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    has_dimension_color(world, true);
}

/// The first dimension is in the view, and no part of it has the color of the selection.
///
/// # Example
/// `planar::dimension_is_plain(world)`
pub fn dimension_is_plain(world: &mut BddWorld) {
    has_dimension_color(world, false);
}

fn has_dimension_color(world: &mut BddWorld, chosen: bool) {
    target_has_selection_color(world, Target::DimensionLine, chosen);
    target_has_selection_color(world, Target::DimensionExtension, chosen);
    let bounds = dimension_bounds(world).expect("text of the dimension");
    let [x, y, width, height] = bounds;
    // The cue of a click on the line can cover the text, and then the picture does not show it.
    if menu_covers(world, rounded([x + width * 0.5, y + height * 0.5])) {
        return;
    }
    hover(world, Target::Empty);
    area_has_selection_color(world, bounds.map(|side| side.round() as i16), chosen);
}

/// The top side of the rectangle is the only selected object, in the color of the selection.
///
/// # Example
/// `planar::top_edge_is_selected(world)`
pub fn top_edge_is_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    target_has_selection_color(world, Target::Edge(Side::Top), true);
}

/// The one selected item is a curve: the cue of the last click names it, and it names no point.
///
/// # Example
/// `planar::curve_replaced_point(world)`
pub fn curve_replaced_point(world: &BddWorld) {
    expect::selected(world, 1);
    let named = wait_for(SETTLE_TIME, || {
        let nodes = world.query_widgets().ok()?;
        let has = |item: &str| nodes.iter().any(|node| node.name.contains(item));
        (has(". Curve (Sketch") && !has(". Point (Sketch")).then_some(())
    });
    assert!(
        named.is_some(),
        "cue of the click: expected a curve and no point"
    );
}

/// Each entity is where it was when the earlier steps noted the sketch.
///
/// # Example
/// `planar::geometry_is_unchanged(world)`
pub fn geometry_is_unchanged(world: &BddWorld) {
    let (start, now) = (trace::start(world), trace::shapes(world));
    let pairs = || start.iter().zip(&now);
    let same = start.len() == now.len() && pairs().all(|(before, after)| before.is_same(after));
    assert!(same, "sketch: expected {start:?}, got {now:?}");
}

/// The geometry is unchanged, and the sketch still shows its dimension.
///
/// # Example
/// `planar::geometry_and_dimension_remain(world)`
pub fn geometry_and_dimension_remain(world: &BddWorld) {
    geometry_is_unchanged(world);
    dimension_bounds(world).expect("text of the dimension");
}
