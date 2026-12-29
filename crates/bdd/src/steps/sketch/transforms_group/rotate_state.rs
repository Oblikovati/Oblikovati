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

    fn has_shape_of(&self, other: &Self) -> bool {
        let mut pairs = self.points.iter().zip(&other.points);
        self.kind == other.kind
            && self.points.len() == other.points.len()
            && (self.radius - other.radius).abs() < SAME_CM
            && pairs.all(|(a, b)| distance(*a, *b) < SAME_CM)
    }
}

/// The curves that the user selected for Rotate, and the center.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Picks {
    pub(super) sources: Vec<u64>,
    pub(super) center: Place,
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
    let picks = picks(world);
    let newest = states(world).pop().unwrap_or_default();
    let mut sources = newest;
    sources.retain(|curve| picks.sources.contains(&curve.id));
    assert_eq!(sources.len(), picks.sources.len(), "sources of {picks:?}");
    let turn = |curve: &Curve| curve.turned(picks.center, degrees);
    sources.iter().map(turn).collect()
}

/// Rotate moved the selected curves by `degrees`, and it moved no other curve.
///
/// # Example
/// `rotate_state::is_turned(world, 90.0)`
pub(super) fn is_turned(world: &mut BddWorld, degrees: f64) {
    let turned = turned_sources(world, degrees);
    let mut wanted = states(world).pop().unwrap_or_default();
    for curve in &mut wanted {
        if let Some(moved) = turned.iter().find(|moved| moved.id == curve.id) {
            curve.clone_from(moved);
        }
    }
    settles_at(world, &wanted);
    note(world);
}

/// Rotate added a copy of the selected curves at `degrees`, and it moved no other curve.
///
/// # Example
/// `rotate_state::is_copied(world, 90.0)`
pub(super) fn is_copied(world: &mut BddWorld, degrees: f64) {
    let mut wanted = states(world).pop().unwrap_or_default();
    wanted.extend(turned_sources(world, degrees));
    settles_at(world, &wanted);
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

fn settles_at(world: &BddWorld, wanted: &[Curve]) {
    let mut found = Vec::new();
    let settled = wait_for(SETTLE_TIME, || {
        found = curves(world);
        are_same(&found, wanted).then_some(())
    });
    assert!(
        settled.is_some(),
        "curves of the sketch: expected {wanted:?}, got {found:?} (cm)"
    );
}

/// Each wanted curve has a curve of its own. A copy has a new number, thus only the shapes count.
fn are_same(found: &[Curve], wanted: &[Curve]) -> bool {
    let mut free: Vec<&Curve> = found.iter().collect();
    let mut take = |curve: &Curve| {
        let at = free.iter().position(|other| other.has_shape_of(curve));
        at.map(|at| free.swap_remove(at)).is_some()
    };
    found.len() == wanted.len() && wanted.iter().all(&mut take)
}

#[cfg(test)]
mod tests {
    use super::{Curve, are_same};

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
        assert!(turned.has_shape_of(&line(1, [[1.0, 1.0], [1.0, 3.0]])));
        assert!(!turned.has_shape_of(&source));
    }

    #[test]
    fn two_equal_curves_need_two_wanted_curves() {
        let [a, b] = [1, 2].map(|id| line(id, [[0.0, 0.0], [1.0, 0.0]]));
        let other = line(3, [[0.0, 0.0], [0.0, 1.0]]);
        assert!(are_same(&[a.clone(), b.clone()], &[b.clone(), a.clone()]));
        assert!(!are_same(&[a.clone(), other], &[a.clone(), b]));
        assert!(!are_same(&[a.clone(), a.clone()], &[a]));
    }
}
