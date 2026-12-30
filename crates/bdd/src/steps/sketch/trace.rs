// SPDX-License-Identifier: GPL-2.0-only
//! The geometry of the sketch at the last start of a command and at the last Undo or Redo (#4430).
//! A check compares the live geometry with these states, thus no step holds a coordinate.

use super::shared_asserts::{active_sketch_entities, distance, entity_points_cm};
use crate::{wait::wait_for, world::BddWorld};
use serde::{Deserialize, Serialize};
use std::time::Duration;

const SETTLE_TIME: Duration = Duration::from_millis(3000);
/// The state of the scenario has the trace under this name.
const TRACE: &str = "sketch_trace";
/// Two places nearer than this, in centimeters, are one place.
const SAME_CM: f64 = 1.0e-6; // tol:test
/// A click is on a complete pixel, thus a place from the pointer has this error, in centimeters.
const ON_PIXEL_CM: f64 = 0.02; // tol:test

/// One entity of the sketch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Shape {
    kind: String,
    points: Vec<[f64; 2]>,
    radius: f64,
    construction: bool,
}

impl Shape {
    fn is_same(&self, other: &Self) -> bool {
        let mut pairs = self.points.iter().zip(&other.points);
        self.kind == other.kind
            && self.construction == other.construction
            && self.points.len() == other.points.len()
            && (self.radius - other.radius).abs() < SAME_CM
            && pairs.all(|(a, b)| distance(*a, *b) < SAME_CM)
    }
}

/// The noted states of the sketch.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Trace {
    /// At the last start of a command, or when the document opened.
    start: Option<Vec<Shape>>,
    /// Before the last Undo or Redo.
    before: Option<Vec<Shape>>,
    /// What each Redo must bring back; Undo adds a state, and Redo removes it.
    undone: Vec<Vec<Shape>>,
    /// What the last Redo must bring back.
    redone: Option<Vec<Shape>>,
}

fn shapes(world: &BddWorld) -> Vec<Shape> {
    let rows = active_sketch_entities(world).into_iter();
    let shape = |row: oblikovati_api::wire::SketchEntityInfo| Shape {
        points: entity_points_cm(&row),
        radius: row.radius,
        construction: row.construction,
        kind: row.kind,
    };
    rows.map(shape).collect()
}

fn trace(world: &BddWorld) -> Trace {
    let text = world.sketch.kv.get(TRACE);
    text.map(|text| serde_json::from_str(text).expect("trace as JSON"))
        .unwrap_or_default()
}

fn keep(world: &mut BddWorld, trace: &Trace) {
    let text = serde_json::to_string(trace).expect("trace as JSON");
    world.sketch.kv.insert(TRACE.into(), text);
}

/// Note the geometry before a command changes it. A note needs a sketch in edit.
///
/// # Example
/// `trace::note_start(world)`
pub(super) fn note_start(world: &mut BddWorld) {
    if world.sketch.active_sketch_index.is_none() {
        return;
    }
    let noted = Trace {
        start: Some(shapes(world)),
        ..Trace::default()
    };
    keep(world, &noted);
}

/// Note the geometry before Undo.
///
/// # Example
/// `trace::note_undo(world)`
pub(super) fn note_undo(world: &mut BddWorld) {
    if world.sketch.active_sketch_index.is_none() {
        return;
    }
    let mut noted = trace(world);
    let now = shapes(world);
    noted.undone.push(now.clone());
    noted.before = Some(now);
    noted.redone = None;
    keep(world, &noted);
}

/// Note the geometry before Redo.
///
/// # Example
/// `trace::note_redo(world)`
pub(super) fn note_redo(world: &mut BddWorld) {
    if world.sketch.active_sketch_index.is_none() {
        return;
    }
    let mut noted = trace(world);
    noted.before = Some(shapes(world));
    noted.redone = noted.undone.pop();
    keep(world, &noted);
}

/// Each shape of `part` has its own equal shape in `whole`.
fn has_all(whole: &[Shape], part: &[Shape]) -> bool {
    let mut free: Vec<&Shape> = whole.iter().collect();
    part.iter().all(|shape| {
        let found = free.iter().position(|other| other.is_same(shape));
        found.map(|index| free.swap_remove(index)).is_some()
    })
}

fn is_equal(first: &[Shape], second: &[Shape]) -> bool {
    first.len() == second.len() && has_all(first, second)
}

fn settles(world: &BddWorld, wanted: &str, noted: &[Shape], is_right: impl Fn(&[Shape]) -> bool) {
    let settled = wait_for(SETTLE_TIME, || is_right(&shapes(world)).then_some(()));
    assert!(
        settled.is_some(),
        "sketch: expected {wanted} (noted: {noted:?}), got {:?}",
        shapes(world)
    );
}

fn start(world: &BddWorld) -> Vec<Shape> {
    let start = trace(world).start;
    start.expect("sketch: expected an earlier step that opens the sketch or starts a command")
}

fn before(world: &BddWorld) -> Vec<Shape> {
    let before = trace(world).before;
    before.expect("sketch: expected an earlier step that presses Undo or Redo")
}

/// The geometry is as it was at the start of the command.
///
/// # Example
/// `trace::is_unchanged(world)`
pub(super) fn is_unchanged(world: &BddWorld) {
    let start = start(world);
    settles(world, "no change since the start", &start, |now| {
        is_equal(now, &start)
    });
}

/// The command added `count` entities of the wire kind `kind`, and it kept all others.
///
/// # Example
/// `trace::has_new(world, "circle", 3)`
pub(super) fn has_new(world: &BddWorld, kind: &str, count: usize) {
    let start = start(world);
    let number = |shapes: &[Shape]| shapes.iter().filter(|shape| shape.kind == kind).count();
    let wanted = number(&start) + count;
    settles(
        world,
        &format!("{wanted} entities of the kind {kind:?}"),
        &start,
        |now| number(now) == wanted && has_all(now, &start),
    );
}

/// The result of the command is in the sketch, together with all earlier geometry.
///
/// # Example
/// `trace::has_result(world)`
pub(super) fn has_result(world: &BddWorld) {
    let start = start(world);
    settles(world, "new geometry beside the old one", &start, |now| {
        now.len() > start.len() && has_all(now, &start)
    });
}

/// The lines of the sketch at the start of the command, in centimeters.
///
/// # Example
/// `trace::start_lines(world)`
pub(super) fn start_lines(world: &BddWorld) -> Vec<[[f64; 2]; 2]> {
    let shapes = start(world).into_iter();
    let lines = shapes.filter(|shape| shape.kind == "line");
    let ends = lines.filter_map(|line| Some([*line.points.first()?, *line.points.last()?]));
    ends.collect()
}

/// A place on a line that is not its middle and not an end.
///
/// # Example
/// `trace::place_on([[0.0, 0.0], [10.0, 0.0]])` is `[3.0, 0.0]`.
pub(super) fn place_on([from, to]: [[f64; 2]; 2]) -> [f64; 2] {
    [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * 0.3)
}

/// The command changed the geometry.
///
/// # Example
/// `trace::is_changed(world)`
pub(super) fn is_changed(world: &BddWorld) {
    let start = start(world);
    settles(world, "a change since the start", &start, |now| {
        !is_equal(now, &start)
    });
}

/// The radii of the circles and of the arcs at the start of the command, in centimeters.
///
/// # Example
/// `trace::start_radii(world)`
pub(super) fn start_radii(world: &BddWorld) -> Vec<f64> {
    let radii = start(world).into_iter().map(|shape| shape.radius);
    radii.filter(|radius| *radius > 0.0).collect()
}

/// The command changed the geometry, but one end or center at least is where it was.
///
/// # Example
/// `trace::keeps_a_point(world)`
pub(super) fn keeps_a_point(world: &BddWorld) {
    let start = start(world);
    let old: Vec<[f64; 2]> = curve_points(&start);
    let is_old = |at: &[f64; 2]| old.iter().any(|other| distance(*at, *other) < SAME_CM);
    settles(world, "a change around a fixed point", &start, |now| {
        !is_equal(now, &start) && curve_points(now).iter().any(is_old)
    });
}

/// The points of all curves. The origin of the sketch never moves, thus single points do not count.
fn curve_points(shapes: &[Shape]) -> Vec<[f64; 2]> {
    let curves = shapes.iter().filter(|shape| shape.kind != "point");
    curves.flat_map(|shape| shape.points.clone()).collect()
}

/// The command changed exactly `count` curves.
///
/// # Example
/// `trace::has_moved(world, 1)`
pub(super) fn has_moved(world: &BddWorld, count: usize) {
    let start = start(world);
    settles(world, &format!("{count} changed curves"), &start, |now| {
        let curves = now.iter().filter(|shape| shape.kind != "point");
        let changed = curves.filter(|shape| !start.iter().any(|old| old.is_same(shape)));
        changed.count() == count
    });
}

/// The command added `count` entities of the wire kind `kind`. It can shorten the other ones.
///
/// # Example
/// `trace::has_more(world, "arc", 1)`
pub(super) fn has_more(world: &BddWorld, kind: &str, count: usize) {
    let start = start(world);
    let number = |shapes: &[Shape]| shapes.iter().filter(|shape| shape.kind == kind).count();
    let wanted = number(&start) + count;
    settles(
        world,
        &format!("{wanted} entities of the kind {kind:?}"),
        &start,
        |now| number(now) == wanted,
    );
}

/// The newest curve of the kind `kind` has its center at `at`, in centimeters. The center of a line
/// is its middle.
///
/// # Example
/// `trace::has_center(world, "arc", [0.0, 0.0])`
pub(super) fn has_center(world: &BddWorld, kind: &str, at: [f64; 2]) {
    let wanted = format!("the center of the {kind} at {at:?}");
    settles(world, &wanted, &[], |now| {
        let newest = now.iter().rev().find(|shape| shape.kind == kind);
        let center = newest.and_then(center_of);
        center.is_some_and(|center| distance(center, at) < SAME_CM)
    });
}

/// A line of the sketch has its middle at `at`, in centimeters.
///
/// # Example
/// `trace::has_line_middle(world, [0.8, 0.0])`
pub(super) fn has_line_middle(world: &BddWorld, at: [f64; 2]) {
    settles(
        world,
        &format!("a line with its middle at {at:?}"),
        &[],
        |now| {
            let lines = now.iter().filter(|shape| shape.kind == "line");
            let mut middles = lines.filter_map(center_of);
            middles.any(|middle| distance(middle, at) < ON_PIXEL_CM)
        },
    );
}

fn center_of(shape: &Shape) -> Option<[f64; 2]> {
    let [first, last] = [*shape.points.first()?, *shape.points.last()?];
    let middle = [(first[0] + last[0]) / 2.0, (first[1] + last[1]) / 2.0];
    Some(if shape.kind == "line" { middle } else { first })
}

/// The last Undo or Redo removed geometry.
///
/// # Example
/// `trace::went_away(world)`
pub(super) fn went_away(world: &BddWorld) {
    if trace(world).before.is_none() {
        // A shared step of another area pressed Ctrl+Z and did not note the state.
        return is_unchanged(world);
    }
    let before = before(world);
    settles(world, "less geometry", &before, |now| {
        now.len() < before.len()
    });
}

/// The last Undo or Redo changed the geometry. After Undo of the only command, the geometry is as
/// it was at the start.
///
/// # Example
/// `trace::is_reverted(world)`
pub(super) fn is_reverted(world: &BddWorld) {
    if trace(world).before.is_none() {
        return is_unchanged(world);
    }
    let before = before(world);
    let start = trace(world).start;
    settles(world, "the state before the command", &before, |now| {
        let at_start = start.as_ref().is_none_or(|start| is_equal(now, start));
        !is_equal(now, &before) && at_start
    });
}

/// The last Redo brought back all that Undo took away. When Undo itself brings geometry back, the
/// sketch has more geometry than before.
///
/// # Example
/// `trace::came_back(world)`
pub(super) fn came_back(world: &BddWorld) {
    if trace(world).before.is_none() {
        return is_changed(world);
    }
    let before = before(world);
    let redone = trace(world).redone;
    settles(world, "the geometry again", &before, |now| match &redone {
        Some(redone) => is_equal(now, redone) && !is_equal(now, &before),
        None => now.len() > before.len(),
    });
}

#[cfg(test)]
mod tests {
    use super::{Shape, has_all, is_equal};

    fn circle(x: f64) -> Shape {
        Shape {
            kind: "circle".into(),
            points: vec![[x, 0.0]],
            radius: 1.0,
            construction: false,
        }
    }

    #[test]
    fn two_equal_shapes_need_two_partners() {
        assert!(has_all(&[circle(0.0), circle(1.0)], &[circle(1.0)]));
        assert!(!has_all(&[circle(0.0)], &[circle(0.0), circle(0.0)]));
    }

    #[test]
    fn the_order_of_the_shapes_is_not_important() {
        assert!(is_equal(
            &[circle(0.0), circle(1.0)],
            &[circle(1.0), circle(0.0)]
        ));
        assert!(!is_equal(&[circle(0.0)], &[circle(2.0)]));
    }
}
