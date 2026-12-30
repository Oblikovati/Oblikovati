// SPDX-License-Identifier: GPL-2.0-only
//! The two separate points P and Q of the Horizontal and Vertical scenarios (#4430). The mouse
//! selects them, and the Measure panel tells where they are.

use super::super::{dimensions_group::round_tool, measure_tool, pick};
use super::common;
use crate::{steps::expect, world::BddWorld};
use oblikovati_api::wire::SketchArgs;

/// Where P and Q are before a relation, as Measure writes a position.
pub(super) const BASELINE: [&str; 2] = ["(0.000, -26.793, -38.544)", "(0.000, -34.701, -48.052)"];
/// What a relation asks for before the first point and before the second one.
const FIRST: &str = "Select sketch entities to constrain";
const SECOND: &str = "Select the next entity";

/// Start `command` and select P, then wait until it asks for the next item.
///
/// # Example
/// `point_pair::pick_first(world, "Sketch.Vertical")`
pub(super) fn pick_first(world: &mut BddWorld, command: &str) {
    pick::look_at_sketch(world);
    let [first, _] = common::free_point_pair(world);
    common::invoke_tool(world, command);
    pick::click(world, first);
    expect::status(world, &[SECOND]);
}

/// Start `command` and select P, then Q. The document gets one relation.
///
/// # Example
/// `point_pair::relate(world, "Sketch.Horizontal")`
pub(super) fn relate(world: &mut BddWorld, command: &str) {
    let [_, second] = common::free_point_pair(world);
    pick_first(world, command);
    pick::click(world, second);
    asks_for_first(world);
    assert_eq!(relations(world), 1, "relations after {command} on P and Q");
}

/// The command waits for the second point.
///
/// # Example
/// `point_pair::asks_for_second(world)`
pub(super) fn asks_for_second(world: &BddWorld) {
    expect::status(world, &[SECOND]);
}

/// The command waits for the first item again.
///
/// # Example
/// `point_pair::asks_for_first(world)`
pub(super) fn asks_for_first(world: &BddWorld) {
    expect::status(world, &[FIRST]);
}

/// Leave the command and select P and Q with Measure.
///
/// # Example
/// `point_pair::measure(world)`
pub(super) fn measure(world: &mut BddWorld) {
    round_tool::leave(world);
    let pair = common::free_point_pair(world);
    measure_tool::select(world, &pair);
}

/// Measure tells the positions of P and Q.
///
/// # Example
/// `point_pair::are_at(world, point_pair::BASELINE)`
pub(super) fn are_at(world: &BddWorld, places: [&str; 2]) {
    measure_tool::reports(world, &["Selection 1: Point", "Selection 2: Point"]);
    let rows = measure_tool::rows(world);
    let shown = measured_places(&rows);
    assert_eq!(shown, places, "positions of P and Q in Measure");
}

/// Measure tells the position `place` of P with `number` 0, or of Q with 1.
///
/// # Example
/// `point_pair::is_at(world, 0, point_pair::BASELINE[0])`
pub(super) fn is_at(world: &BddWorld, number: usize, place: &str) {
    let rows = measure_tool::rows(world);
    let shown = measured_places(&rows).get(number).copied();
    assert_eq!(shown, Some(place), "position {number} in {rows:?}");
}

/// The pixels of P and Q.
///
/// # Example
/// `point_pair::pixels(world)`
pub(super) fn pixels(world: &BddWorld) -> [[i16; 2]; 2] {
    let places = common::free_point_pair(world).map(|target| match target {
        pick::Target::At(at) => at,
        other => panic!("free point: expected a place, got {other:?}"),
    });
    let shown = pick::pixels_at(world, &places);
    [shown[0], shown[1]]
}

/// Measure tells `millimeters` between P and Q.
///
/// # Example
/// `point_pair::is_apart(world, "9.507")`
pub(super) fn is_apart(world: &BddWorld, millimeters: &str) {
    measure_tool::reports(world, &[&format!("Minimum Distance {millimeters} mm")]);
}

/// Measure tells the same coordinate `value` of P and Q on the global axis `axis`, 0 for X.
///
/// # Example
/// `point_pair::share_coordinate(world, 1, "-34.701")`
pub(super) fn share_coordinate(world: &BddWorld, axis: usize, value: &str) {
    let rows = measure_tool::rows(world);
    let shown = measured_places(&rows);
    let shared = shown
        .iter()
        .filter(|place| coordinate(place, axis) == Some(value));
    assert_eq!(
        shared.count(),
        2,
        "coordinate {axis}: expected {value} two times in {rows:?}"
    );
}

/// The document has no relation, and P and Q are where they were.
///
/// # Example
/// `point_pair::are_free(world)`
pub(super) fn are_free(world: &mut BddWorld) {
    has_no_relation(world);
    are_at_baseline(world);
}

/// The document has no relation.
///
/// # Example
/// `point_pair::has_no_relation(world)`
pub(super) fn has_no_relation(world: &BddWorld) {
    assert_eq!(relations(world), 0, "relations of P and Q");
}

/// Measure tells that P and Q are at the recorded start, and closes again.
///
/// # Example
/// `point_pair::are_at_baseline(world)`
pub(super) fn are_at_baseline(world: &mut BddWorld) {
    measure(world);
    are_at(world, BASELINE);
    measure_tool::close(world);
}

/// The number of relations in the active sketch.
fn relations(world: &BddWorld) -> usize {
    let sketch_index = common::active_sketch_index(world);
    let client = world.client().expect("wire client");
    let listed = client.sketch().constraints(&SketchArgs { sketch_index });
    let listed = listed.expect("sketch.constraints");
    listed.constraints.unwrap_or_default().len()
}

/// The positions in the rows of Measure, in the order of the selection.
fn measured_places<'a>(rows: &'a [String]) -> Vec<&'a str> {
    let place = |row: &'a String| row.strip_prefix("Point ")?.strip_suffix(" mm");
    rows.iter().filter_map(place).collect()
}

fn coordinate(place: &str, axis: usize) -> Option<&str> {
    let numbers = place.strip_prefix('(')?.strip_suffix(')')?;
    numbers.split(", ").nth(axis)
}

#[cfg(test)]
mod tests {
    use super::{BASELINE, coordinate, measured_places};

    #[test]
    fn the_rows_of_measure_give_the_positions_in_their_order() {
        let point = |place: &str| format!("Point {place} mm");
        let [first, second] = BASELINE.map(point);
        let rows = [
            "Selection 1: Point".into(),
            first,
            "Selection 2: Point".into(),
            second,
        ];
        assert_eq!(measured_places(&rows), BASELINE);
    }

    #[test]
    fn a_position_has_one_coordinate_for_each_axis() {
        let read = [0, 1, 2, 3].map(|axis| coordinate(BASELINE[0], axis));
        let expected = [Some("0.000"), Some("-26.793"), Some("-38.544"), None];
        assert_eq!(read, expected);
    }
}
