// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for the angular-dimension apex helper in `wire_dimensions_ext`.

use crate::slices::wire_dimensions_ext::line_intersection;

#[test]
fn line_intersection_finds_the_apex_of_two_crossing_edges() {
    let (da, db) = ([1.0, 0.0], [0.0, 1.0]);
    let cross = da[0] * db[1] - da[1] * db[0];
    let apex = line_intersection([-5.0, 2.0], da, [3.0, -7.0], db, cross);
    assert_eq!(apex, [3.0, 2.0]);
}

#[test]
fn line_intersection_extends_edges_that_do_not_touch() {
    let s = std::f64::consts::FRAC_1_SQRT_2;
    let (da, db) = ([s, s], [s, -s]);
    let cross = da[0] * db[1] - da[1] * db[0];
    let apex = line_intersection([0.0, 0.0], da, [10.0, 0.0], db, cross);
    // tol:metric — two rounded 1/sqrt(2) products; 1e-12 mm is far below sheet resolution.
    assert!(
        (apex[0] - 5.0).abs() < 1e-12 && (apex[1] - 5.0).abs() < 1e-12,
        "{apex:?}"
    );
}
