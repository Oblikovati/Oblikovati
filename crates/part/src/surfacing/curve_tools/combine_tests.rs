// SPDX-License-Identifier: GPL-2.0-only
//! The curve of a plan and an elevation (#4405).
use super::combine::combine_projections;
use crate::surfacing::curves::NurbsCurve3D;

fn curve(points: &[[f64; 3]]) -> NurbsCurve3D {
    NurbsCurve3D::from_cvs(points.len() - 1, points.to_vec(), None).expect("test curve")
}

/// y = x * (4 - x) over `from` to `from + 4`, with x from the start of the curve.
fn plan(from: f64) -> NurbsCurve3D {
    curve(&[
        [from, 0.0, 0.0],
        [from + 2.0, 8.0, 0.0],
        [from + 4.0, 0.0, 0.0],
    ])
}

/// z = x * x / 4 over 0 to `to`.
fn elevation(to: f64) -> NurbsCurve3D {
    curve(&[[0.0; 3], [to / 2.0, 0.0, 0.0], [to, 0.0, to * to / 4.0]])
}

fn assert_on_both(combined: &NurbsCurve3D, [low, high]: [f64; 2]) {
    let (start, end) = combined.domain();
    let at = |i: u32| combined.eval(start + (end - start) * f64::from(i) / 40.0);
    let gap = |p: [f64; 3]| {
        (p[1] - p[0] * (4.0 - p[0]))
            .abs()
            .max((p[2] - p[0] * p[0] / 4.0).abs())
    };
    let worst = (0..=40).map(|i| gap(at(i))).fold(0.0, f64::max);
    assert!(worst < 2e-4, "{worst} cm from the two views");
    let mut ends = [at(0)[0], at(40)[0]];
    ends.sort_by(f64::total_cmp);
    assert!(
        (ends[0] - low).abs() < 1e-6 && (ends[1] - high).abs() < 1e-6,
        "{ends:?}"
    );
}

#[test]
fn each_view_of_the_result_is_its_curve() {
    let combined = combine_projections([&plan(0.0), &elevation(4.0)], None).expect("combined");
    assert_on_both(&combined, [0.0, 4.0]);
}

#[test]
fn only_the_part_that_both_views_show_is_made() {
    let combined = combine_projections([&plan(0.0), &elevation(3.0)], None).expect("combined");
    assert_on_both(&combined, [0.0, 3.0]);
}

#[test]
fn a_direction_replaces_the_normal_of_a_straight_curve() {
    let slope = curve(&[[0.0; 3], [4.0, 0.0, 2.0]]);
    let refusal = combine_projections([&plan(0.0), &slope], None).expect_err("no plane");
    assert!(refusal.contains("direction"), "{refusal}");
    let given = Some([[0.0, 0.0, 1.0], [0.0, 1.0, 0.0]]);
    let combined = combine_projections([&plan(0.0), &slope], given).expect("combined");
    let (start, end) = combined.domain();
    let middle = combined.eval(0.5 * (start + end));
    assert!((middle[2] - middle[0] / 2.0).abs() < 1e-4, "{middle:?}");
}

#[test]
fn views_beside_each_other_do_not_overlap() {
    let refusal = combine_projections([&plan(20.0), &elevation(4.0)], None).expect_err("apart");
    assert_eq!(refusal, "projections do not overlap");
}

#[test]
fn parallel_directions_are_refused() {
    let up = [0.0, 0.0, 1.0];
    let refusal = combine_projections([&plan(0.0), &elevation(4.0)], Some([up, up]));
    assert!(refusal.expect_err("parallel").contains("not parallel"));
}

/// The arch turns back along X, thus the arch leads and the elevation follows.
#[test]
fn one_curve_can_turn_back() {
    let bow = curve(&[[0.0; 3], [6.0, 2.0, 0.0], [0.0, 4.0, 0.0]]);
    for pair in [[&bow, &elevation(4.0)], [&elevation(4.0), &bow]] {
        let combined = combine_projections(pair, None).expect("combined");
        let (start, end) = combined.domain();
        let middle = combined.eval(0.5 * (start + end));
        assert!(
            (middle[0] - 3.0).abs() < 1e-4 && (middle[2] - 2.25).abs() < 1e-3,
            "{middle:?}"
        );
    }
    let refusal = combine_projections([&bow, &elevation(2.0)], None).expect_err("two pieces");
    assert!(refusal.contains("expected it inside"), "{refusal}");
}
