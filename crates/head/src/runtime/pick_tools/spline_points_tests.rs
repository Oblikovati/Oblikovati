// SPDX-License-Identifier: GPL-2.0-only
//! The places of a curve at its knots (#4405).
use super::*;
use oblikovati_api::types::Point;

fn curve(degree: i64, xs: &[f64], knots: &[f64]) -> BSplineCurveDef {
    let pole = |x: &f64| Point {
        x: *x,
        y: x * x,
        z: 0.0,
    };
    BSplineCurveDef {
        degree,
        poles: Some(xs.iter().map(pole).collect()),
        knots: Some(knots.to_vec()),
        ..BSplineCurveDef::default()
    }
}

#[test]
fn a_line_with_three_knots_has_three_edit_points() {
    let places = knot_places(&curve(1, &[0.0, 1.0, 3.0], &[0.0, 0.0, 0.5, 1.0, 1.0]));
    assert_eq!(places, [[0.0; 3], [1.0, 1.0, 0.0], [3.0, 9.0, 0.0]]);
}

#[test]
fn a_curve_of_degree_two_is_between_its_cvs_at_the_middle_knot() {
    let knots = [0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0];
    let places = knot_places(&curve(2, &[0.0, 1.0, 2.0, 3.0], &knots));
    assert_eq!(places.len(), 3);
    assert_eq!(places[1], [1.5, 2.5, 0.0]);
    assert_eq!(places[2], [3.0, 9.0, 0.0]);
}

#[test]
fn a_wrong_number_of_knots_gives_no_points() {
    assert!(knot_places(&curve(2, &[0.0, 1.0, 2.0], &[0.0, 1.0])).is_empty());
}
