// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn a_movement_names_the_nearest_of_the_eight_directions() {
    let cases = [
        ([0., -50.], Some(0)),
        ([40., -40.], Some(1)),
        ([50., 0.], Some(2)),
        ([0., 50.], Some(4)),
        ([-50., 0.], Some(6)),
        ([-40., -40.], Some(7)),
        ([-10., -50.], Some(0)),
        ([20., 0.], None),
    ];
    for (movement, quadrant) in cases {
        assert_eq!(flicked_quadrant(movement, 28.), quadrant, "{movement:?}");
    }
}
