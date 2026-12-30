// SPDX-License-Identifier: GPL-2.0-only
//! The shape of a thin plate through known points (#4405).

use super::*;

#[test]
fn a_plate_through_points_of_a_plane_is_the_plane() {
    let plane = |[x, y]: [f64; 2]| 3.0 + 0.5 * x - 2.0 * y;
    let places = [
        [0.0, 0.0],
        [40.0, 0.0],
        [40.0, 30.0],
        [0.0, 30.0],
        [11.0, 7.0],
    ];
    let plate = ThinPlate::through(&places.map(|at| (at, plane(at)))).expect("a plate");
    for at in [[20.0, 15.0], [3.0, 28.0], places[4]] {
        assert!((plate.height(at) - plane(at)).abs() < 1e-9, "{at:?}");
    }
}

#[test]
fn two_heights_at_one_place_give_no_plate() {
    let points = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [0.0, 1.0]];
    let heights = [0.0, 0.0, 0.0, 1.0];
    let pairs: Vec<_> = points.into_iter().zip(heights).collect();
    assert!(ThinPlate::through(&pairs).is_err());
}
