// SPDX-License-Identifier: GPL-2.0-only
//! Insert Vertex on a planar control-vertex spline, and the states of the spline before and after
//! each insertion, for the checks of Undo and Redo (#4430).

use super::{
    super::{
        pick::{self, Target},
        primitives_group::rect_shape::CHANGE_TIME,
        shared_asserts::distance,
    },
    spline_draw,
    spline_math::curve_samples,
};
use crate::{steps::expect, wait::wait_for, world::BddWorld};

type Place = [f64; 2];

const ROW: &str = "Insert Vertex";
const PROMPT: &str = "a position on the spline for more control";
/// The place in the scenario state for the vertices after each step.
const STATES: &str = "spline_states";
/// Two states are equal when no vertex moved by more than this, in centimeters.
const SAME_CM: f64 = 1.0e-6;
/// Places on the curve, near enough to each other to find a part of its width.
const SAMPLES: usize = 400;

/// Choose Insert Vertex in the menu of the curve, and keep the state of the spline.
///
/// # Example
/// `spline_history::start(world)`
pub(super) fn start(world: &mut BddWorld) {
    if states(world).is_empty() {
        note(world);
    }
    spline_draw::choose_curve_menu(world, ROW);
}

/// Click the curve at `part` (0 to 1) of its width from its left end, and keep the new state.
///
/// # Example
/// `spline_history::click_from_left(world, 0.4)`
pub(super) fn click_from_left(world: &mut BddWorld, part: f64) {
    let vertices = spline_draw::spline_points_cm(world);
    let places = curve_samples(&vertices, SAMPLES);
    let screen_x: Vec<i16> = pick::pixels_at(world, &places)
        .iter()
        .map(|at| at[0])
        .collect();
    pick::click(world, Target::At(places[index_at(&screen_x, part)]));
    note_change(world);
}

/// Wait until the spline is different from its newest state, and keep the new state. Without a
/// change, the newest state is there two times, and [`added_one`] fails.
///
/// # Example
/// `spline_history::note(world); spline_history::note_change(world)`
pub(super) fn note_change(world: &mut BddWorld) {
    let states = states(world);
    let newest = states
        .last()
        .expect("a state of the spline before the change");
    let moved = || (!is_same(&spline_draw::spline_points_cm(world), newest)).then_some(());
    wait_for(CHANGE_TIME, moved);
    note(world);
}

/// The sample that is nearest to `part` of the way from the left end to the right one.
fn index_at(screen_x: &[i16], part: f64) -> usize {
    let [first, last] = [screen_x[0], screen_x[screen_x.len() - 1]].map(f64::from);
    let wanted = first.min(last) + (last - first).abs() * part;
    let gap = |index: &usize| (f64::from(screen_x[*index]) - wanted).abs();
    let nearest = (0..screen_x.len()).min_by(|a, b| gap(a).total_cmp(&gap(b)));
    nearest.expect("samples of the curve")
}

/// Insert a vertex at `part` in a command of its own. A failed insertion ends the scenario here.
///
/// # Example
/// `spline_history::insert_and_leave(world, &[0.3, 0.7])`
pub(super) fn insert_and_leave(world: &mut BddWorld, parts: &[f64]) {
    start(world);
    for part in parts {
        click_from_left(world, *part);
        added_one(world);
    }
    super::super::primitives_group::rect_tool::leave(world);
}

/// The last click gave one more vertex to the spline.
///
/// # Example
/// `spline_history::added_one(world)`
pub(super) fn added_one(world: &BddWorld) {
    let states = states(world);
    let [.., before, after] = states.as_slice() else {
        panic!("spline: expected the states before and after a click, got {states:?}");
    };
    assert!(
        after.len() == before.len() + 1,
        "control polygon: expected {} vertices, got {after:?}",
        before.len() + 1
    );
}

/// The spline has the state from `back` insertions before the last one.
///
/// # Example
/// `spline_history::is_at(world, 1)`
pub(super) fn is_at(world: &BddWorld, back: usize) {
    let states = states(world);
    let index = states.len().checked_sub(back + 1);
    let wanted = index.map(|index| &states[index]);
    let wanted = wanted.unwrap_or_else(|| panic!("spline: expected state {back}, got {states:?}"));
    let same = || is_same(&spline_draw::spline_points_cm(world), wanted).then_some(());
    let settled = wait_for(CHANGE_TIME, same);
    let found = spline_draw::spline_points_cm(world);
    assert!(
        settled.is_some(),
        "control polygon: expected {wanted:?}, got {found:?}"
    );
}

/// The command waits for the next place on the curve.
///
/// # Example
/// `spline_history::asks_for_place(world)`
pub(super) fn asks_for_place(world: &BddWorld) {
    expect::status(world, &[PROMPT]);
}

/// Keep the vertices of the spline as its newest state.
///
/// # Example
/// `spline_history::note(world)`
pub(super) fn note(world: &mut BddWorld) {
    let mut states = states(world);
    states.push(spline_draw::spline_points_cm(world));
    let text = serde_json::to_string(&states).expect("states as JSON");
    world.sketch.kv.insert(STATES.into(), text);
}

/// The noted states of the spline, from the first one.
pub(super) fn states(world: &BddWorld) -> Vec<Vec<Place>> {
    let text = world.sketch.kv.get(STATES);
    text.map(|text| serde_json::from_str(text).expect("states as JSON"))
        .unwrap_or_default()
}

fn is_same(a: &[Place], b: &[Place]) -> bool {
    let mut pairs = a.iter().zip(b);
    a.len() == b.len() && pairs.all(|(a, b)| distance(*a, *b) < SAME_CM)
}

#[cfg(test)]
mod tests {
    use super::{index_at, is_same};

    #[test]
    fn a_part_of_the_width_starts_at_the_left_end() {
        assert_eq!(index_at(&[100, 140, 180, 200], 0.4), 1);
        assert_eq!(index_at(&[200, 180, 140, 100], 0.4), 2);
    }

    #[test]
    fn a_state_with_one_more_vertex_is_different() {
        let before = [[0.0, 0.0], [1.0, 0.0]];
        assert!(is_same(&before, &before));
        assert!(!is_same(&before, &[[0.0, 0.0], [0.5, 0.1], [1.0, 0.0]]));
        assert!(!is_same(&before, &[[0.0, 0.0], [1.0, 0.001]]));
    }
}
