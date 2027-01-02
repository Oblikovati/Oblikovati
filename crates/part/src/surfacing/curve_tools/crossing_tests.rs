// SPDX-License-Identifier: GPL-2.0-only
//! The kept part of a trimmed curve (#4405).
use super::crossing::*;
use crate::{surfacing::curves::NurbsCurve3D, vec3};

fn curve(points: &[[f64; 3]]) -> NurbsCurve3D {
    NurbsCurve3D::from_cvs(points.len() - 1, points.to_vec(), None).expect("test curve")
}

fn end(curve: &NurbsCurve3D) -> [f64; 3] {
    curve.eval(curve.domain().1)
}

#[test]
fn the_kept_part_ends_at_the_crossing() {
    let line = curve(&[[0.0; 3], [8.0, 0.0, 0.0]]);
    let cutter = curve(&[[2.0, -1.0, 0.0], [2.0, 3.0, 0.0]]);
    let left = trim_curve_at_crossing(&line, &cutter, false).expect("left part");
    let right = trim_curve_at_crossing(&line, &cutter, true).expect("right part");
    assert!(vec3::dist(end(&left), [2.0, 0.0, 0.0]) < 1e-9);
    assert!(vec3::dist(right.eval(right.domain().0), [2.0, 0.0, 0.0]) < 1e-9);
    assert_eq!(left.domain().0, line.domain().0);
    assert!((left.domain().1 - 0.25).abs() < 1e-9, "{:?}", left.domain());
}

#[test]
fn a_cutter_that_crosses_two_times_gives_the_first_and_the_last_place() {
    let line = curve(&[[0.0; 3], [8.0, 0.0, 0.0]]);
    let bow = curve(&[[1.0, -2.0, 0.0], [4.0, 6.0, 0.0], [7.0, -2.0, 0.0]]);
    let found = crossings(&line, &bow);
    assert_eq!(found.len(), 2, "{found:?}");
    let left = trim_curve_at_crossing(&line, &bow, false).expect("left part");
    let right = trim_curve_at_crossing(&line, &bow, true).expect("right part");
    assert!(end(&left)[0] < right.eval(right.domain().0)[0]);
}

#[test]
fn a_cutter_above_the_curve_is_refused() {
    let line = curve(&[[0.0; 3], [8.0, 0.0, 0.0]]);
    let above = curve(&[[2.0, -1.0, 0.1], [2.0, 3.0, 0.1]]);
    let refusal = trim_curve_at_crossing(&line, &above, false).expect_err("no crossing");
    assert!(refusal.contains("does not cross"), "{refusal}");
}
