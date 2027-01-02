// SPDX-License-Identifier: GPL-2.0-only
//! The Equation Curve panel of a planar sketch in the live window (#4430): the steps type the
//! equations and click the buttons, and the checks compare the curves of the sketch.

use crate::steps::sketch::shared_asserts::{active_sketch_entities, distance};
use crate::wait::wait_for;
use crate::world::BddWorld;
use std::time::Duration;

pub type Place = [f64; 2];

/// The contract name of the curve.
pub const KIND: &str = "equationCurve";

/// The scenario state has the equation curves after each step here.
pub const STATES: &str = "equation_states";

pub const CHANGE_TIME: Duration = Duration::from_millis(4000);

/// Two curves are equal when their points differ by less than this, in centimeters.
pub const SAME_CM: f64 = 1.0e-6;

/// The end points of each equation curve of the sketch, in centimeters.
pub fn curves(world: &BddWorld) -> Vec<Vec<Place>> {
    let rows = active_sketch_entities(world).into_iter();
    let rows = rows.filter(|row| row.kind == KIND);
    rows.map(|row| super::common::entity_points_cm(&row))
        .collect()
}

pub fn states(world: &BddWorld) -> Vec<Vec<Vec<Place>>> {
    let text = world.sketch.kv.get(STATES);
    text.map(|text| serde_json::from_str(text).expect("states as JSON"))
        .unwrap_or_default()
}

pub fn is_same(found: &[Vec<Place>], wanted: &[Vec<Place>]) -> bool {
    let near = |(a, b): (&Place, &Place)| distance(*a, *b) < SAME_CM;
    let same = |(a, b): (&Vec<Place>, &Vec<Place>)| a.len() == b.len() && a.iter().zip(b).all(near);
    found.len() == wanted.len() && found.iter().zip(wanted).all(same)
}

/// The equation curves are as in the state `back` changes before the newest one.
///
/// # Example
/// `equation_tool::is_at(world, 1)` after one Undo.
pub fn is_at(world: &BddWorld, back: usize) {
    let states = states(world);
    let index = states.len().checked_sub(back + 1);
    let index = index.unwrap_or_else(|| panic!("states: expected {back} changes, got {states:?}"));
    let wanted = &states[index];
    let settled = wait_for(CHANGE_TIME, || {
        is_same(&curves(world), wanted).then_some(())
    });
    assert!(
        settled.is_some(),
        "equation curves: expected {wanted:?}, got {:?} (cm)",
        curves(world)
    );
}

/// The two ends of the newest equation curve, in centimeters.
///
/// # Example
/// `let [start, end] = equation_tool::ends(world);`
pub fn ends(world: &BddWorld) -> [Place; 2] {
    let curves = curves(world);
    match curves.last().map(Vec::as_slice) {
        Some([start, .., end]) => [*start, *end],
        other => panic!("equation curve: expected its two ends, got {other:?}"),
    }
}
