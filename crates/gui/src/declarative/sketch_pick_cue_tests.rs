// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the place of the cue beside a click in a sketch (#4430).

use super::{DISTANCE, side_of_click};

#[test]
fn the_cue_goes_to_the_left_of_a_click_at_the_right_edge() {
    assert_eq!(side_of_click(400.0, 150.0, 1000.0), (400.0 + DISTANCE, 0.0));
    assert_eq!(side_of_click(900.0, 150.0, 1000.0), (900.0 - DISTANCE, 1.0));
}
