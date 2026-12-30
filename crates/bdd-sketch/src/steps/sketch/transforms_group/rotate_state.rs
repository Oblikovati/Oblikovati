// SPDX-License-Identifier: GPL-2.0-only
//! The curves of the sketch before and after each rotation (#4430). The checks calculate the wanted
//! places from the noted curves, the center, and the angle, thus no step holds a coordinate.

use super::super::shared_asserts::{active_sketch_entities, distance, entity_points_cm};
use crate::{wait::wait_for, world::BddWorld};
use serde::{Deserialize, Serialize};
use std::time::Duration;

pub(super) type Place = [f64; 2];

const SETTLE_TIME: Duration = Duration::from_millis(3000);
const STATES: &str = "rotate_states";
const PICKS: &str = "rotate_picks";
/// Two places nearer than this, in centimeters, are one place.
const SAME_CM: f64 = 1.0e-6; // tol:test

/// A curve of the sketch: its points, and its radius when it is round.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Curve {
    id: u64,
    kind: String,
    pub(super) points: Vec<Place>,
    pub(super) radius: f64,
}

impl Curve {
    /// The curve after a rotation around `center`; a positive angle turns the X axis to the Y axis.
    pub(super) fn turned(&self, center: Place, degrees: f64) -> Self {
        let turn = |point: &Place| turned_place(*point, center, degrees);
        Self {
            points: self.points.iter().map(turn).collect(),
            ..self.clone()
        }
    }

    fn has_shape_of(&self, other: &Self, near: f64) -> bool {
        let mut pairs = self.points.iter().zip(&other.points);
        self.kind == other.kind
            && self.points.len() == other.points.len()
            && (self.radius - other.radius).abs() < SAME_CM
            && pairs.all(|(a, b)| distance(*a, *b) < near)
    }
}

/// The curves that the user selected for Rotate, and the center.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Picks {
    pub(super) sources: Vec<u64>,
    pub(super) center: Place,
}

impl Curve {
    /// The curve at another place, `by` centimeters away.
    pub(super) fn shifted(&self, by: Place) -> Self {
        let points = self.points.iter().map(|[x, y]| [x + by[0], y + by[1]]);
        Self {
            points: points.collect(),
            ..self.clone()
        }
    }
}

impl Curve {
    /// The curve `factor` times larger, seen from `base`.
    pub(super) fn scaled(&self, base: Place, factor: f64) -> Self {
        let scale = |at: &Place| [0, 1].map(|axis| base[axis] + (at[axis] - base[axis]) * factor);
        Self {
            points: self.points.iter().map(scale).collect(),
            radius: self.radius * factor,
            ..self.clone()
        }
    }

    /// The distance between the two ends of a line, in centimeters.
    pub(super) fn length(&self) -> f64 {
        distance(self.points[0], self.points[1])
    }
}

fn turned_place(point: Place, center: Place, degrees: f64) -> Place {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let [x, y] = [point[0] - center[0], point[1] - center[1]];
    [center[0] + x * cos - y * sin, center[1] + x * sin + y * cos]
}

/// All curves of the sketch. The points of a curve are in its own row.
pub(super) fn curves(world: &BddWorld) -> Vec<Curve> {
    let rows = active_sketch_entities(world).into_iter();
    let rows = rows.filter(|row| row.kind != "point");
    let curve = |row: oblikovati_api::wire::SketchEntityInfo| Curve {
        id: row.id,
        points: entity_points_cm(&row),
        radius: row.radius,
        kind: row.kind,
    };
    rows.map(curve).collect()
}

fn states(world: &BddWorld) -> Vec<Vec<Curve>> {
    let text = world.sketch.kv.get(STATES);
    text.map(|text| serde_json::from_str(text).expect("states as JSON"))
        .unwrap_or_default()
}

/// Keep the curves as the newest state.
///
/// # Example
/// `rotate_state::note(world)`
pub(super) fn note(world: &mut BddWorld) {
    let mut states = states(world);
    states.push(curves(world));
    let text = serde_json::to_string(&states).expect("states as JSON");
    world.sketch.kv.insert(STATES.into(), text);
}

/// Keep the curves only when the scenario has no state yet.
///
/// # Example
/// `rotate_state::note_first(world)`
pub(super) fn note_first(world: &mut BddWorld) {
    if states(world).is_empty() {
        note(world);
    }
}

/// Keep what the user selected, for the checks of the preview and of the result.
///
/// # Example
/// `rotate_state::keep_picks(world, &picks)`
pub(super) fn keep_picks(world: &mut BddWorld, picks: &Picks) {
    let text = serde_json::to_string(picks).expect("picks as JSON");
    world.sketch.kv.insert(PICKS.into(), text);
}

/// The curves of the newest state.
///
/// # Example
/// `rotate_state::noted_curves(world)[0].points`
pub(super) fn noted_curves(world: &BddWorld) -> Vec<Curve> {
    states(world).pop().unwrap_or_default()
}

/// The curve `before` as it is in the sketch now.
///
/// # Example
/// `rotate_state::now_of(world, &before)`
pub(super) fn now_of(world: &BddWorld, before: &Curve) -> Curve {
    let now = curves(world).into_iter().find(|now| now.id == before.id);
    now.unwrap_or_else(|| panic!("sketch: expected the curve {before:?}"))
}

/// What the user selected in Rotate.
///
/// # Example
/// `rotate_state::picks(world).center`
pub(super) fn picks(world: &BddWorld) -> Picks {
    let text = world.sketch.kv.get(PICKS);
    let text = text.expect("Rotate: expected an earlier step that selects the geometry");
    serde_json::from_str(text).expect("picks as JSON")
}

/// The selected curves in the newest state, after a rotation by `degrees`.
///
/// # Example
/// `rotate_state::turned_sources(world, 45.0)`
pub(super) fn turned_sources(world: &BddWorld, degrees: f64) -> Vec<Curve> {
    let center = picks(world).center;
    let sources = sources(world).into_iter();
    sources.map(|curve| curve.turned(center, degrees)).collect()
}

/// The selected curves in the newest state.
///
/// # Example
/// `rotate_state::sources(world)`
pub(super) fn sources(world: &BddWorld) -> Vec<Curve> {
    let picks = picks(world);
    let mut sources = states(world).pop().unwrap_or_default();
    sources.retain(|curve| picks.sources.contains(&curve.id));
    assert_eq!(sources.len(), picks.sources.len(), "sources of {picks:?}");
    sources
}

/// Rotate moved the selected curves by `degrees`, and it moved no other curve.
///
/// # Example
/// `rotate_state::is_turned(world, 90.0)`
pub(super) fn is_turned(world: &mut BddWorld, degrees: f64) {
    let turned = turned_sources(world, degrees);
    are_replaced(world, &turned, SAME_CM);
}

/// The curves `moved` are at their new places, at most `near` centimeters away, and each other
/// curve is where it was. The sketch becomes the newest state.
///
/// # Example
/// `rotate_state::are_replaced(world, &moved, 0.01)`
pub(super) fn are_replaced(world: &mut BddWorld, moved: &[Curve], near: f64) {
    let mut wanted = states(world).pop().unwrap_or_default();
    for curve in &mut wanted {
        if let Some(moved) = moved.iter().find(|moved| moved.id == curve.id) {
            curve.clone_from(moved);
        }
    }
    settles_near(world, &wanted, near);
    note(world);
}

/// Rotate added a copy of the selected curves at `degrees`, and it moved no other curve.
///
/// # Example
/// `rotate_state::is_copied(world, 90.0)`
pub(super) fn is_copied(world: &mut BddWorld, degrees: f64) {
    let copies = turned_sources(world, degrees);
    are_added(world, copies, SAME_CM);
}

/// The sketch has the curves `added` more than before, at most `near` centimeters away from their
/// places. The sketch becomes the newest state.
///
/// # Example
/// `rotate_state::are_added(world, copies, 0.01)`
pub(super) fn are_added(world: &mut BddWorld, added: Vec<Curve>, near: f64) {
    let mut wanted = states(world).pop().unwrap_or_default();
    wanted.extend(added);
    settles_near(world, &wanted, near);
    note(world);
}

/// The noted sources are at `moved`. The curves that a relation connects to them can change too. The
/// sketch becomes the newest state.
///
/// # Example
/// `rotate_state::have_moved(world, &moved, 0.02)`
pub(super) fn have_moved(world: &mut BddWorld, moved: &[Curve], near: f64) {
    let mut found = Vec::new();
    let settled = wait_for(SETTLE_TIME, || {
        found = curves(world);
        found.retain(|curve| moved.iter().any(|wanted| wanted.id == curve.id));
        are_same(&found, moved, near).then_some(())
    });
    assert!(
        settled.is_some(),
        "moved curves of the sketch: expected {moved:?}, got {found:?} (cm)"
    );
    note(world);
}

/// The sketch has `count` curves of the wire kind `kind` more than before, at any place, and each
/// earlier curve is where it was. The sketch becomes the newest state.
///
/// # Example
/// `rotate_state::has_more(world, "ellipse", 1)`
pub(super) fn has_more(world: &mut BddWorld, kind: &str, count: usize) {
    let before = states(world).pop().unwrap_or_default();
    let fits = |found: &[Curve]| {
        let added = found.iter().filter(|curve| !before.contains(curve));
        let of_kind = added.clone().filter(|curve| curve.kind == kind).count();
        found.len() == before.len() + count && added.count() == count && of_kind == count
    };
    let settled = wait_for(SETTLE_TIME, || fits(&curves(world)).then_some(()));
    assert!(
        settled.is_some(),
        "sketch: expected {count} new curves of the kind {kind:?}, got {:?} after {before:?}",
        curves(world)
    );
    note(world);
}

/// The sketch has the curves from `back` changes before the newest one.
///
/// # Example
/// `rotate_state::is_at(world, 1)` after one Undo.
pub(super) fn is_at(world: &BddWorld, back: usize) {
    let states = states(world);
    let index = states.len().checked_sub(back + 1);
    let index = index.unwrap_or_else(|| panic!("states: expected {back} changes, got {states:?}"));
    settles_at(world, &states[index]);
}

/// A line is longer than it was before the last change of a transform tool. The start of the
/// scenario is no reference after the file opened again (stretch-10).
///
/// # Example
/// `rotate_state::a_line_grew(world)`
pub(super) fn a_line_grew(world: &BddWorld) {
    const VISIBLE_CM: f64 = 0.01; // tol:test
    let before = states(world).into_iter().rev().nth(1).unwrap_or_default();
    let mut lines = before.iter().filter(|curve| curve.kind == "line");
    let grew = lines.any(|line| now_of(world, line).length() > line.length() + VISIBLE_CM);
    assert!(
        grew,
        "lines: expected a longer line than in {before:?} (cm)"
    );
}

fn settles_at(world: &BddWorld, wanted: &[Curve]) {
    settles_near(world, wanted, SAME_CM);
}

fn settles_near(world: &BddWorld, wanted: &[Curve], near: f64) {
    let mut found = Vec::new();
    let settled = wait_for(SETTLE_TIME, || {
        found = curves(world);
        are_same(&found, wanted, near).then_some(())
    });
    assert!(
        settled.is_some(),
        "curves of the sketch: expected {wanted:?}, got {found:?} (cm)"
    );
}

/// Each wanted curve has a curve of its own. A copy has a new number, thus only the shapes count.
fn are_same(found: &[Curve], wanted: &[Curve], near: f64) -> bool {
    let mut free: Vec<&Curve> = found.iter().collect();
    let mut take = |curve: &Curve| {
        let at = free
            .iter()
            .position(|other| other.has_shape_of(curve, near));
        at.map(|at| free.swap_remove(at)).is_some()
    };
    found.len() == wanted.len() && wanted.iter().all(&mut take)
}

#[cfg(test)]
mod tests {
    use super::{Curve, SAME_CM, are_same};

    fn line(id: u64, points: [[f64; 2]; 2]) -> Curve {
        Curve {
            id,
            kind: "line".into(),
            points: points.to_vec(),
            radius: 0.0,
        }
    }

    #[test]
    fn a_quarter_turn_puts_the_x_axis_on_the_y_axis() {
        let source = line(1, [[1.0, 1.0], [3.0, 1.0]]);
        let turned = source.turned([1.0, 1.0], 90.0);
        assert!(turned.has_shape_of(&line(1, [[1.0, 1.0], [1.0, 3.0]]), SAME_CM));
        assert!(!turned.has_shape_of(&source, SAME_CM));
    }

    #[test]
    fn a_scale_moves_the_far_end_from_the_base() {
        let source = line(1, [[1.0, 1.0], [3.0, 1.0]]);
        let scaled = source.scaled([1.0, 1.0], 2.0);
        assert!(scaled.has_shape_of(&line(1, [[1.0, 1.0], [5.0, 1.0]]), SAME_CM));
        assert!((scaled.length() - 4.0).abs() < SAME_CM);
    }

    #[test]
    fn two_equal_curves_need_two_wanted_curves() {
        let [a, b] = [1, 2].map(|id| line(id, [[0.0, 0.0], [1.0, 0.0]]));
        let other = line(3, [[0.0, 0.0], [0.0, 1.0]]);
        assert!(are_same(
            &[a.clone(), b.clone()],
            &[b.clone(), a.clone()],
            SAME_CM
        ));
        assert!(!are_same(&[a.clone(), other], &[a.clone(), b], SAME_CM));
        assert!(!are_same(&[a.clone(), a.clone()], &[a], SAME_CM));
    }

    #[test]
    fn a_click_puts_a_shifted_curve_near_its_place() {
        let source = line(1, [[0.0, 0.0], [1.0, 0.0]]);
        let shifted = source.shifted([0.0, 1.0]);
        let clicked = line(1, [[0.004, 1.0], [1.004, 1.0]]);
        assert!(are_same(
            std::slice::from_ref(&clicked),
            std::slice::from_ref(&shifted),
            0.01
        ));
        assert!(!are_same(&[clicked], &[shifted], SAME_CM));
    }
}
