// SPDX-License-Identifier: GPL-2.0-only
//! Typed coordinates in the axes of a construction plane (#4405).
use super::*;

const FRAME: WorkingFrame = WorkingFrame {
    origin: [1.0, 2.0, 3.0],
    axes: [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]],
};

fn placed(relative: bool) -> [f64; 3] {
    let typed = CommandCoord {
        x: 10.0,
        y: 20.0,
        z: 30.0,
        relative,
        has_z: true,
    };
    let placed = FRAME.to_model(typed);
    assert_eq!(placed.relative, relative);
    [placed.x, placed.y, placed.z]
}

#[test]
fn a_point_starts_at_the_origin_of_the_frame_and_a_relative_one_does_not() {
    assert_eq!(placed(false), [31.0, 12.0, 23.0]);
    assert_eq!(placed(true), [30.0, 10.0, 20.0]);
}

#[test]
fn a_number_is_not_changed() {
    let number = CommandToken::Value(4.0);
    assert_eq!(FRAME.token_to_model(number.clone()), number);
}
