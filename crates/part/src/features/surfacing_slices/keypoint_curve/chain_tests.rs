// SPDX-License-Identifier: GPL-2.0-only
use super::*;

const LINE_END: [f64; 3] = [10.0, 0.0, 0.0];

#[test]
fn the_arc_and_the_second_line_continue_the_direction() {
    let parts = line_arc(&[[0.0; 3], LINE_END, [15.0, 5.0, 0.0], [17.0, 12.0, 0.0]]).unwrap();
    assert_eq!(parts.len(), 3);
    // A quarter circle with the center (10, 5) turns X into Y.
    let middle = 5.0 * std::f64::consts::FRAC_1_SQRT_2;
    assert!(
        dist(parts[1][1], [10.0 + middle, 5.0 - middle, 0.0]) < 1e-9,
        "{parts:?}"
    );
    assert!(dist(parts[2][1], [15.0, 12.0, 0.0]) < 1e-9, "{parts:?}");
}

#[test]
fn an_arc_point_straight_ahead_makes_a_line() {
    let parts = line_arc(&[[0.0; 3], LINE_END, [15.0, 0.0, 0.0]]).unwrap();
    assert_eq!(parts[1], [LINE_END, [15.0, 0.0, 0.0]]);
}

#[test]
fn a_chain_does_not_fold_back() {
    let refused = line_arc(&[[0.0; 3], LINE_END, [5.0, 0.0, 0.0]]).unwrap_err();
    assert!(refused.contains("fold back"), "{refused}");
}

#[test]
fn a_closed_polyline_comes_back() {
    let corners = [[0.0; 3], LINE_END, [5.0, 5.0, 0.0]];
    assert_eq!(polyline(&corners, false).unwrap().len(), 2);
    let closed = polyline(&corners, true).unwrap();
    assert_eq!(closed[2], [corners[2], corners[0]]);
    assert!(
        polyline(&corners[..2], true)
            .unwrap_err()
            .contains("3 or more")
    );
    assert!(polyline(&[LINE_END, LINE_END], false).is_err(), "no length");
}
