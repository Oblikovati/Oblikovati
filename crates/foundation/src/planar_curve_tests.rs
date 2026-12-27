// SPDX-License-Identifier: GPL-2.0-only
//! Classification, placement, and union of the exact planar curves (#4397).
use crate::{PlanarArc, PlanarCurve};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

// tol:length — the same resolution that the callers use, in centimetres.
const TOL: f64 = crate::LENGTH_TOLERANCE_CM;

fn arc_of(curve: &PlanarCurve) -> PlanarArc {
    match curve {
        PlanarCurve::Arc(arc) => *arc,
        other => panic!("expected an arc, got {other:?}"),
    }
}

fn close(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) < TOL
}

fn circle(range: [f64; 2]) -> PlanarCurve {
    PlanarCurve::from_conic([1.0, 2.0], [3.0, 0.0], [0.0, 3.0], range, TOL)
}

#[test]
fn a_conic_keeps_each_point_of_its_source() {
    let (u, v) = ([2.0, 0.5], [-0.3, 1.2]);
    let arc = arc_of(&PlanarCurve::from_conic([1.0, -1.0], u, v, [0.4, 2.0], TOL));
    assert!(!arc.is_circular() && arc.radii[0] > arc.radii[1]);
    for (t, at) in [(0.4_f64, arc.start), (2.0, arc.end())] {
        let source = [0, 1].map(|k| [1.0, -1.0][k] + t.cos() * u[k] + t.sin() * v[k]);
        assert!(close(arc.point_at(at), source), "parameter {t}");
    }
}

#[test]
fn a_mirrored_conic_runs_clockwise() {
    let mirrored = PlanarCurve::from_conic([0.0; 2], [2.0, 0.0], [0.0, -2.0], [0.0, 1.0], TOL);
    let arc = arc_of(&mirrored);
    assert!(arc.is_circular() && arc.sweep < 0.0);
    assert!(close(
        arc.point_at(arc.end()),
        [2.0 * 1f64.cos(), -2.0 * 1f64.sin()]
    ));
}

#[test]
fn an_ellipse_that_is_almost_round_stays_an_ellipse() {
    let turn = [0.0, TAU];
    let almost = PlanarCurve::from_conic([0.0; 2], [5.0, 0.0], [0.0, 4.999], turn, TOL);
    assert_eq!(arc_of(&almost).radii, [5.0, 4.999]);
    let round = PlanarCurve::from_conic([0.0; 2], [5.0, 0.0], [0.0, 5.0], turn, TOL);
    assert!(arc_of(&round).is_circular() && arc_of(&round).is_closed());
}

#[test]
fn an_edge_on_circle_is_a_segment_with_its_full_reach() {
    let flat = |range| PlanarCurve::from_conic([1.0, 0.0], [2.0, 0.0], [0.0; 2], range, TOL);
    let reach = |curve| match curve {
        PlanarCurve::Segment { start, end } => [start[0], end[0]],
        other => panic!("expected a segment, got {other:?}"),
    };
    let full = reach(flat([0.0, TAU]));
    assert!((full[0] + 1.0).abs() < TOL && (full[1] - 3.0).abs() < TOL);
    // This arc passes the turning point at pi, thus its reach is larger than its ends.
    let bent = reach(flat([FRAC_PI_2, 1.25 * PI]));
    assert!((bent[0] + 1.0).abs() < TOL && (bent[1] - 1.0).abs() < TOL);
}

#[test]
fn a_similarity_keeps_the_type_and_moves_the_points() {
    let place = |[x, y]: [f64; 2]| [7.0 - 10.0 * y, 3.0 - 10.0 * x];
    for source in [
        circle([0.2, 1.4]),
        PlanarCurve::from_conic([1.0, 2.0], [3.0, 1.0], [0.0, 1.5], [0.2, 1.4], TOL),
    ] {
        let (before, after) = (arc_of(&source), arc_of(&source.map_similar(place)));
        assert_eq!(before.is_circular(), after.is_circular());
        assert!(close(
            after.point_at(after.start),
            place(before.point_at(before.start))
        ));
        assert!(close(
            after.point_at(after.end()),
            place(before.point_at(before.end()))
        ));
    }
}

#[test]
fn display_points_stay_in_the_deflection() {
    let points = circle([0.0, TAU]).display_points(0.01);
    assert!(points.len() > 30 && close(points[0], points[points.len() - 1]));
    for pair in points.windows(2) {
        let middle = [0, 1].map(|k| 0.5 * (pair[0][k] + pair[1][k]));
        assert!(3.0 - (middle[0] - 1.0).hypot(middle[1] - 2.0) <= 0.01 + TOL);
    }
}

#[test]
fn halves_of_a_circle_join_to_one_circle() {
    let halves = vec![
        circle([FRAC_PI_2, 1.5 * PI]),
        circle([-FRAC_PI_2, FRAC_PI_2]),
    ];
    let joined = PlanarCurve::join(halves, TOL);
    assert_eq!(joined.len(), 1);
    assert!(arc_of(&joined[0]).is_closed());
}

#[test]
fn arcs_with_a_gap_stay_apart_until_a_third_arc_fills_it() {
    let (first, second) = (circle([0.0, 1.0]), circle([2.0, 3.0]));
    let apart = PlanarCurve::join(vec![first.clone(), second.clone()], TOL);
    assert_eq!(apart.len(), 2);
    let one = PlanarCurve::join(vec![first, second, circle([1.0, 2.0])], TOL);
    assert_eq!(one.len(), 1);
    assert!((arc_of(&one[0]).sweep - 3.0).abs() < TOL);
}

#[test]
fn an_ellipse_joins_with_its_half_that_has_the_opposite_axis() {
    let half = |u, v| PlanarCurve::from_conic([0.0; 2], u, v, [0.0, PI], TOL);
    let upper = half([3.0, 0.0], [0.0, 1.0]);
    let lower = half([-3.0, 0.0], [0.0, -1.0]);
    let joined = PlanarCurve::join(vec![upper, lower], TOL);
    assert_eq!(joined.len(), 1);
    assert!(arc_of(&joined[0]).is_closed() && !arc_of(&joined[0]).is_circular());
}

#[test]
fn segments_join_only_on_one_line() {
    let part = |start, end| PlanarCurve::Segment { start, end };
    let line = part([0.0, 0.0], [2.0, 0.0]);
    let copy = part([1.5, 0.0], [0.5, 0.0]);
    let joined = PlanarCurve::join(vec![line.clone(), copy], TOL);
    assert_eq!(joined, std::slice::from_ref(&line));
    let bend = part([2.0, 0.0], [2.0, 1.0]);
    let far = part([3.0, 0.0], [4.0, 0.0]);
    assert_eq!(PlanarCurve::join(vec![line, bend, far], TOL).len(), 3);
}

#[test]
fn points_on_a_line_make_a_segment_and_other_points_make_a_path() {
    let line = vec![[2.0, 2.0], [1.0, 1.0], [3.0, 3.0]];
    let reach = PlanarCurve::from_points(line, TOL);
    let expected = |start, end| PlanarCurve::Segment { start, end };
    assert_eq!(reach, expected([1.0, 1.0], [3.0, 3.0]));
    let bent = vec![[0.0, 0.0], [1.0, 0.01], [2.0, 0.0]];
    assert_eq!(
        PlanarCurve::from_points(bent.clone(), TOL),
        PlanarCurve::Path(bent)
    );
}

#[test]
fn a_path_joins_only_with_its_copy() {
    let path = vec![[0.0, 0.0], [1.0, 0.5], [2.0, 0.0]];
    let back: Vec<_> = path.iter().rev().copied().collect();
    let curves = vec![PlanarCurve::Path(path), PlanarCurve::Path(back)];
    assert_eq!(PlanarCurve::join(curves, TOL).len(), 1);
}
