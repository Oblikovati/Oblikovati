// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `coincident` steps for a free point beside two overlapping lines (#4430).
//! The pointer selects each item, and the entities and the Measure panel give the results.

use super::common;
use crate::steps::expect;
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::shared_asserts::{active_sketch_entities, distance, entity_points_cm};
use crate::steps::sketch::{assertions, measure_tool};
use crate::wait::wait_for;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::GEO_CONSTRAINT_POINT_ON_LINE;
use std::time::Duration;

type Place = [f64; 2];

/// The status text before the first pick of a geometric constraint.
const FIRST_PROMPT: &str = "Select sketch entities to constrain";
/// The status text after the first pick of a geometric constraint.
const NEXT_PROMPT: &str = "Select the next entity";
/// The place of the free point before the relation, for the undo check.
const FREE_PLACE: &str = "overlap_free_place";
/// A place on the short line, away from its ends and from the middles of the two lines, which are
/// points of their own for Measure.
const INTERIOR: f64 = 0.75;
const SOLVE_TIME: Duration = Duration::from_millis(3000);
/// The fixture point is 0.0001 mm from the line, thus the solver must bring it nearer than this.
const ON_LINE_CM: f64 = 1.0e-7;

/// The ends of the lines of the sketch, the shortest line first.
fn lines_by_length(world: &BddWorld) -> Vec<[Place; 2]> {
    let entities = active_sketch_entities(world);
    let lines = entities.iter().filter(|entity| entity.kind == "line");
    let mut ends: Vec<[Place; 2]> = lines
        .filter_map(|line| entity_points_cm(line).try_into().ok())
        .collect();
    ends.sort_by(|[a, b], [c, d]| distance(*a, *b).total_cmp(&distance(*c, *d)));
    ends
}

/// The standalone point that is not the projected sketch origin.
fn free_place(world: &BddWorld) -> Place {
    let entities = active_sketch_entities(world);
    let points = entities.iter().filter(|entity| entity.kind == "point");
    let mut places = points.filter_map(|point| entity_points_cm(point).first().copied());
    let free = places.find(|place| distance(*place, [0.0; 2]) > 1.0e-6);
    free.expect("overlap sketch: expected a standalone point away from the origin")
}

fn along([from, to]: [Place; 2], part: f64) -> Place {
    [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * part)
}

/// The distance of `at` from the infinite line through `line`.
fn offset_from([from, to]: [Place; 2], at: Place) -> f64 {
    let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
    ((at[0] - from[0]) * dy - (at[1] - from[1]) * dx).abs() / dx.hypot(dy)
}

/// The free point is on one of the two lines or on its continuation.
fn is_on_a_line(world: &BddWorld) -> bool {
    let place = free_place(world);
    let mut lines = lines_by_length(world).into_iter();
    lines.any(|line| offset_from(line, place) < ON_LINE_CM)
}

/// The two ends of the short line as places to click.
///
/// # Example
/// `measure_tool::select(world, &short_line_ends(world))`
pub(super) fn short_line_ends(world: &BddWorld) -> [Target; 2] {
    lines_by_length(world)[0].map(Target::At)
}

/// The short line, away from each point.
///
/// # Example
/// `pick::click(world, on_short_line(world))`
pub(super) fn on_short_line(world: &BddWorld) -> Target {
    Target::At(along(lines_by_length(world)[0], INTERIOR))
}

/// Where the free point is beside the short line: 0 is its first end, and 1 its second end.
///
/// # Example
/// `assert!(part_along_short_line(world) < 0.0)`
pub(super) fn part_along_short_line(world: &BddWorld) -> f64 {
    let [from, to] = lines_by_length(world)[0];
    let at = free_place(world);
    let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
    ((at[0] - from[0]) * dx + (at[1] - from[1]) * dy) / (dx * dx + dy * dy)
}

fn pick_free_point(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Coincident");
    expect::status(world, &[FIRST_PROMPT]);
    let place = free_place(world);
    pick::click(world, Target::At(place));
}

#[given("the sketch contains one free point and two overlapping collinear segments")]
fn verify_overlap_fixture(world: &mut BddWorld) {
    let lines = lines_by_length(world);
    let [short, long] = lines[..] else {
        panic!("overlap sketch: expected 2 lines, got {lines:?}");
    };
    let gaps = short.map(|end| offset_from(long, end));
    assert!(
        gaps.iter().all(|gap| *gap < 1.0e-3),
        "overlap sketch: expected collinear lines, got the offsets {gaps:?} cm"
    );
    assertions::assert_sketch_kind(world, "point", 1);
    let place = free_place(world);
    let stored = serde_json::to_string(&place).expect("a place as text");
    world.sketch.kv.insert(FREE_PLACE.into(), stored);
}

#[when("the user invoke Coincident and select only the point")]
fn invoke_coincident_select_overlap_point(world: &mut BddWorld) {
    pick_free_point(world);
}

#[then("the command requests a second curve or point")]
fn command_requests_second(world: &mut BddWorld) {
    expect::status(world, &[NEXT_PROMPT]);
}

#[then("Ready returns without visible point movement")]
fn ready_without_point_movement(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    assert_original_place(world);
}

#[when("the user invoke Coincident, select the point, then select a line interior in the overlap")]
fn constrain_point_to_overlap_line(world: &mut BddWorld) {
    pick_free_point(world);
    expect::status(world, &[NEXT_PROMPT]);
    let short = lines_by_length(world)[0];
    pick::click(world, Target::At(along(short, INTERIOR)));
}

#[then("the point lies on the supporting line and a Coincident marker appears")]
#[then("the constrained position returns")]
fn point_on_supporting_line(world: &mut BddWorld) {
    let solved = wait_for(SOLVE_TIME, || is_on_a_line(world).then_some(()));
    let place = free_place(world);
    let lines = lines_by_length(world);
    assert!(
        solved.is_some(),
        "free point {place:?}: expected on one of the lines {lines:?}"
    );
    assertions::assert_sketch_constraint_kind(world, &GEO_CONSTRAINT_POINT_ON_LINE.0, 1);
    expect::label_shown(world, "Coincident constraint");
}

#[when("the user press Escape then Ctrl+Z")]
fn escape_then_undo(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    expect::status(world, &["Ready"]);
    common::undo_step(world);
}

#[then("the original visible point position returns")]
fn original_point_position_returns(world: &mut BddWorld) {
    let is_free = |world: &BddWorld| {
        let sketch = common::active_sketch_index(world);
        assertions::sketch_constraints(world, sketch).is_empty()
    };
    let undone = wait_for(SOLVE_TIME, || is_free(world).then_some(()));
    undone.expect("overlap sketch: expected no relation after Ctrl+Z");
    assert_original_place(world);
}

fn assert_original_place(world: &BddWorld) {
    let stored = world.sketch.kv.get(FREE_PLACE);
    let stored = stored.expect("the place of the free point before the relation");
    let first: Place = serde_json::from_str(stored).expect("two numbers");
    let place = free_place(world);
    assert!(
        distance(first, place) < 1.0e-9,
        "free point: expected {first:?} cm, got {place:?} cm"
    );
}

#[when("the user measure the point and the 17.120 mm segment")]
fn measure_point_and_short_segment(world: &mut BddWorld) {
    let short = lines_by_length(world)[0];
    let place = free_place(world);
    let targets = [Target::At(place), Target::At(along(short, INTERIOR))];
    measure_tool::select(world, &targets);
}

#[then("Measure identifies a Point and a Curve of length 17.120 mm")]
fn measure_identifies_point_and_short_curve(world: &mut BddWorld) {
    let rows = [
        "Selection 1: Point",
        "Selection 2: Curve",
        "Length 17.120 mm",
    ];
    measure_tool::reports(world, &rows);
}

#[then("the minimum distance is 0.000 mm at displayed precision")]
fn minimum_distance_zero(world: &mut BddWorld) {
    measure_tool::reports(world, &["Minimum Distance 0.000 mm"]);
}

#[then("the maximum distance is 23.939 mm")]
fn maximum_distance_recorded(world: &mut BddWorld) {
    measure_tool::reports(world, &["Maximum Distance 23.939 mm"]);
}
