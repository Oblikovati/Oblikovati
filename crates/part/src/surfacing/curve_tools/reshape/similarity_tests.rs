// SPDX-License-Identifier: GPL-2.0-only
//! Turns and scales about a point.
use super::{super::test_curves::assert_at, Similarity, turn_between};
use crate::vec3;

#[test]
fn a_shift_keeps_the_direction_and_the_size() {
    let moved = Similarity::shift([1.0, 0.0, 0.0], [1.0, 2.0, 0.0]);
    assert_at(moved.place([3.0, 0.0, 5.0]), [3.0, 2.0, 5.0]);
}

#[test]
fn a_similarity_turns_and_scales_about_its_point() {
    let turn = turn_between([1.0, 0.0, 0.0], [0.0, 3.0, 0.0]);
    let moved = Similarity {
        from: [1.0, 1.0, 0.0],
        to: [0.0; 3],
        turn,
        scale: 2.0,
    };
    assert_at(moved.place([2.0, 1.0, 1.0]), [0.0, 2.0, 2.0]);
}

#[test]
fn opposite_directions_turn_by_half_a_turn() {
    let from = [0.0, 2.0, 0.0];
    let turn = turn_between(from, [0.0, -5.0, 0.0]);
    let moved = Similarity {
        from: [0.0; 3],
        to: [0.0; 3],
        turn,
        scale: 1.0,
    };
    assert_at(moved.place(from), vec3::scale(from, -1.0));
}
