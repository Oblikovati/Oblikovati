// SPDX-License-Identifier: GPL-2.0-only
//! The old part of an extended curve stays, and the new part goes through the points.
use super::{super::test_curves::*, extend_curve};
use crate::surfacing::{curve_tools::build_rational_arc, curves::NurbsCurve3D};

const MORE: [[f64; 3]; 2] = [[4.0, -1.0, 0.0], [5.5, -1.0, 1.0]];

fn assert_keeps(longer: &NurbsCurve3D, source: &NurbsCurve3D) {
    let (start, end) = source.domain();
    for step in 0..=20 {
        let at = start + f64::from(step) / 20.0 * (end - start);
        assert_at(longer.eval(at), source.eval(at));
    }
}

/// Scenario curve-add-points-01: four CVs and two points give six CVs.
#[test]
fn two_points_give_two_control_points_and_keep_the_old_part() {
    let source = bow();
    let longer = extend_curve(&source, &MORE, false).expect("extend");
    assert_eq!((longer.degree, longer.control_points.len()), (3, 6));
    assert_keeps(&longer, &source);
    assert_at(longer.eval(longer.knots[5]), MORE[0]);
    assert_at(ends(&longer)[1], MORE[1]);
}

#[test]
fn points_before_the_start_keep_the_end() {
    let source = bow();
    let longer = extend_curve(&source, &[[-1.0, 0.0, 0.0]], true).expect("extend");
    assert_at(ends(&longer)[0], [-1.0, 0.0, 0.0]);
    assert_at(ends(&longer)[1], ends(&source)[1]);
    assert_eq!(longer.control_points.len(), 5);
}

#[test]
fn each_degree_keeps_its_old_part_and_its_smoothness() {
    for degree in 1..=6 {
        let points: Vec<_> = (0..degree + 3)
            .map(|i| [i as f64, (i % 3) as f64, 0.5])
            .collect();
        let source = NurbsCurve3D::from_cvs(degree, points, None).expect("source");
        let longer = extend_curve(&source, &[[12.0, 1.0, 0.0]], false).expect("extend");
        assert_keeps(&longer, &source);
        let end = source.domain().1;
        let inner = longer.knots.iter().filter(|knot| **knot == end);
        assert_eq!(inner.count(), 1, "degree {degree}");
    }
}

#[test]
fn a_rational_arc_keeps_its_radius() {
    let (x, y) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let arc = build_rational_arc([0.0; 3], x, y, 2.0, 1.0).expect("arc");
    let longer = extend_curve(&arc, &[[0.8, 2.0, 0.0]], false).expect("extend");
    assert_keeps(&longer, &arc);
}

#[test]
fn a_closed_curve_no_points_and_a_point_at_the_end_are_refused() {
    let closed = curve(&[[0.0; 3], [1.0, 1.0, 0.0], [2.0, -1.0, 0.0], [0.0; 3]]);
    let refused = [
        extend_curve(&closed, &MORE, false),
        extend_curve(&bow(), &[], false),
        extend_curve(&bow(), &[[3.0, 0.0, 0.0]], false),
        extend_curve(&bow(), &[[f64::NAN, 0.0, 0.0]], false),
    ];
    for result in refused {
        let reason = result.expect_err("refused");
        assert!(reason.contains("expected"), "{reason}");
    }
}
