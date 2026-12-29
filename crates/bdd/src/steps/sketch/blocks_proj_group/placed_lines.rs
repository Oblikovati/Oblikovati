// SPDX-License-Identifier: GPL-2.0-only
//! Place Block and Measure on the line of `Block1` in the live window (#4430).

use super::super::{
    dimensions_group::{line_tool, round_tool},
    format_text_group::curve_format,
    measure_tool,
    pick::{self, Target},
    shared::{active_sketch_index, invoke_tool, tap_key},
};
use crate::{steps::expect, wait::wait_for, world::BddWorld};
use oblikovati_api::wire::SketchArgs;
use std::time::Duration;

type Place = [f64; 2];

const PLACE_TIME: Duration = Duration::from_millis(3000);
/// Length of the line of `Block1`, in centimeters: the contract does not give the curves of a
/// block, and Measure checks this value.
const LINE_LENGTH: f64 = 20.6514;
/// Distance of the target above the origin, in centimeters.
const TARGET_HEIGHT: f64 = 10.1698;
/// A click on the line, away from its ends and its middle.
const LINE_PART: f64 = 0.3;
/// The part of the sketch that the view shows: both lines with some space.
const VIEW_SIZE: f64 = 24.0;
/// A placed block is at a place when it is nearer than this, in centimeters.
const SAME_PLACE: f64 = 1e-6;

/// The free point of the fixture at the named height above the origin.
///
/// # Example
/// `placed_lines::target(world)`
pub(super) fn target(world: &BddWorld) -> Place {
    let points = line_tool::free_points(world);
    let places: Vec<Place> = points
        .iter()
        .filter_map(|point| match point {
            Target::At(at) => Some(*at),
            _ => None,
        })
        .collect();
    let is_target = |at: &&Place| (at[0]).hypot(at[1] - TARGET_HEIGHT) < SAME_PLACE;
    let found = places.iter().find(is_target);
    *found.unwrap_or_else(|| panic!("target 101.698 mm above the origin: got {places:?}"))
}

/// Start Place Block and click the sketch origin.
pub(super) fn place_first(world: &mut BddWorld) {
    invoke_tool(world, "Sketch.PlaceBlock");
    let middle = [LINE_LENGTH / 2.0, TARGET_HEIGHT / 2.0];
    pick::look_at_area(world, middle, VIEW_SIZE);
    pick::click(world, Target::At([0.0, 0.0]));
    are_at(world, &[[0.0, 0.0]]);
}

/// Click the target for the second block.
fn place_second(world: &mut BddWorld) {
    let at = target(world);
    pick::click(world, Target::At(at));
    are_at(world, &[[0.0, 0.0], at]);
}

/// The sketch has one block at each of `places`, in the order of the clicks.
fn are_at(world: &BddWorld, places: &[Place]) {
    let mut found = Vec::new();
    let settled = wait_for(PLACE_TIME, || {
        found = origins(world);
        let fits = |(at, wanted): (&Place, &Place)| {
            (at[0] - wanted[0]).hypot(at[1] - wanted[1]) < SAME_PLACE
        };
        let all = found.len() == places.len() && found.iter().zip(places).all(fits);
        all.then_some(())
    });
    assert!(
        settled.is_some(),
        "placed blocks: expected them at {places:?}, got {found:?}"
    );
}

fn origins(world: &BddWorld) -> Vec<Place> {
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

/// Open Measure and click the line of each placed block.
pub(super) fn measure_both(world: &mut BddWorld) {
    round_tool::leave(world);
    let along = LINE_LENGTH * LINE_PART;
    let lines = origins(world).into_iter();
    let picks: Vec<Target> = lines.map(|[x, y]| Target::At([x + along, y])).collect();
    assert_eq!(picks.len(), 2, "placed blocks: expected two");
    measure_tool::select(world, &picks);
}

/// Each of the two selected curves has the length `row`, for example "Length 206.514 mm".
pub(super) fn both_have(world: &BddWorld, row: &str) {
    measure_tool::reports(world, &["Selection 1: Curve", "Selection 2: Curve", row]);
    let rows = measure_tool::rows(world);
    let count = rows.iter().filter(|shown| *shown == row).count();
    assert_eq!(count, 2, "{row:?} for each curve: got {rows:?}");
}

/// The document has a block definition with curves, and the sketch has no placed block. Measure
/// reads the length of the line after its placement.
pub(super) fn has_only_definition(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let listed = client.sketch().block_definitions();
    let definitions = listed.expect("sketch.blockDefinitions").definitions;
    let definitions = definitions.unwrap_or_default();
    let is_line = definitions
        .iter()
        .any(|block| block.name == "Block1" && block.entity_count > 0);
    assert!(
        is_line,
        "Block1: expected its definition, got {definitions:?}"
    );
    are_at(world, &[]);
}

/// The menu of the active placement has the snaps and the checked projection.
pub(super) fn menu_has_snaps(world: &BddWorld) {
    curve_format::row_is_offered(world, "Point Snaps");
    curve_format::row_is_checked(world, "Autoproject");
}

/// Close the menu, then click the target.
pub(super) fn dismiss_and_place_second(world: &mut BddWorld) {
    tap_key(world, "Escape");
    expect::menu_open(world, false);
    place_second(world);
}
