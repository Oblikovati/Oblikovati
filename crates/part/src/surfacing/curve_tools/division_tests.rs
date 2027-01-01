// SPDX-License-Identifier: GPL-2.0-only
//! Inflections, crossings, and the order of the divisions (#4405).
use super::{build_rational_arc, crossing_places, divisions, inflections};
use crate::surfacing::curves::NurbsCurve3D;
use std::f64::consts::TAU;

fn curve(points: &[[f64; 3]]) -> NurbsCurve3D {
    let degree = (points.len() - 1).min(3);
    NurbsCurve3D::from_cvs(degree, points.to_vec(), None).expect("test curve")
}

fn circle() -> NurbsCurve3D {
    let (x, y) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    build_rational_arc([0.0; 3], x, y, 2.0, TAU).expect("test circle")
}

fn assert_near(found: &[f64], expected: &[f64]) {
    let same = found
        .iter()
        .zip(expected)
        .all(|(a, b)| (a - b).abs() < 1e-6);
    assert!(
        same && found.len() == expected.len(),
        "{found:?} != {expected:?}"
    );
}

#[test]
fn an_s_curve_has_one_inflection() {
    let bow = curve(&[[0.0; 3], [3.0, 2.0, 0.0], [6.0, -2.0, 0.0], [9.0, 0.0, 0.0]]);
    assert_near(&inflections(&bow), &[0.5]);
}

#[test]
fn an_arc_a_line_and_a_space_curve_have_no_inflection() {
    let line = curve(&[[0.0; 3], [3.0, 0.0, 0.0], [6.0, 0.0, 0.0], [9.0, 0.0, 0.0]]);
    let twisted = curve(&[[0.0; 3], [3.0, 2.0, 0.0], [6.0, -2.0, 3.0], [9.0, 0.0, 0.0]]);
    for without in [circle(), line, twisted] {
        assert_near(&inflections(&without), &[]);
    }
}

#[test]
fn a_straight_part_between_two_bends_is_no_inflection() {
    let ys = [0.0, 1.0, 1.0, 0.0, -1.0, -2.0, -3.0, -4.0, -4.0, -3.0];
    let cvs: Vec<_> = (0..).zip(ys).map(|(x, y)| [f64::from(x), y, 0.0]).collect();
    assert_near(&inflections(&curve(&cvs)), &[]);
}

#[test]
fn lines_cross_inside_and_not_at_their_ends() {
    let line = curve(&[[0.0; 3], [8.0, 0.0, 0.0]]);
    let across = curve(&[[2.0, -1.0, 0.0], [2.0, 3.0, 0.0]]);
    let at_end = curve(&[[8.0, -1.0, 0.0], [8.0, 3.0, 0.0]]);
    assert_near(&crossing_places(&[line, across, at_end], 0), &[0.25]);
}

#[test]
fn two_lines_on_each_other_divide_at_the_ends_of_the_common_part() {
    let line = curve(&[[0.0; 3], [8.0, 0.0, 0.0]]);
    let on_it = curve(&[[2.0, 0.0, 0.0], [6.0, 0.0, 0.0]]);
    assert_near(&crossing_places(&[line, on_it], 0), &[0.25, 0.75]);
}

#[test]
fn a_loop_crosses_itself_at_two_parameters() {
    let ribbon = curve(&[[0.0; 3], [6.0, 4.0, 0.0], [-2.0, 4.0, 0.0], [4.0, 0.0, 0.0]]);
    let found = crossing_places(std::slice::from_ref(&ribbon), 0);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!((found[0] + found[1] - 1.0).abs() < 1e-6, "{found:?}");
}

#[test]
fn a_line_crosses_a_circle_at_its_start_and_opposite() {
    let line = curve(&[[-4.0, 0.0, 0.0], [4.0, 0.0, 0.0]]);
    assert_near(&crossing_places(&[circle(), line], 0), &[0.0, 0.5]);
}

#[test]
fn the_last_division_is_the_first_and_each_is_a_fraction_of_the_rest() {
    assert_near(&divisions((0.0, 2.0), false, &[0.5, 1.0]), &[0.5, 0.5]);
    // The circle opens at 0.75, and its range is then 0.75 to 1.75.
    assert_near(&divisions((0.0, 1.0), true, &[0.25, 0.75]), &[0.75, 0.5]);
    assert_near(&divisions((0.0, 1.0), true, &[0.0]), &[]);
}
