// SPDX-License-Identifier: GPL-2.0-only
//! A clipped curve keeps its type and its exact geometry.
use crate::{PlanarArc, PlanarBorder, PlanarCurve};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_3, PI, TAU};

const TOL: f64 = 1e-9;

fn left_of(x: f64) -> PlanarBorder {
    PlanarBorder::HalfPlane {
        normal: [1.0, 0.0],
        offset: x,
    }
}

fn disc(center: [f64; 2], radius: f64) -> PlanarBorder {
    PlanarBorder::Disc { center, radius }
}

fn arc(radii: [f64; 2], start: f64, sweep: f64) -> PlanarCurve {
    PlanarCurve::Arc(PlanarArc {
        center: [0.0; 2],
        axis: [1.0, 0.0],
        radii,
        start,
        sweep,
    })
}

fn sweeps(curves: &[PlanarCurve]) -> Vec<f64> {
    let sweep = |curve: &PlanarCurve| match curve {
        PlanarCurve::Arc(arc) => arc.sweep,
        other => panic!("expected an arc, got {other:?}"),
    };
    curves.iter().map(sweep).collect()
}

fn assert_near(found: f64, expected: f64) {
    assert!((found - expected).abs() < TOL, "{found} != {expected}");
}

#[test]
fn a_segment_through_a_disc_keeps_the_chord() {
    let line = PlanarCurve::Segment {
        start: [-9.0, 3.0],
        end: [9.0, 3.0],
    };
    let kept = line.clip(&[disc([0.0; 2], 5.0)], TOL);
    let [PlanarCurve::Segment { start, end }] = kept[..] else {
        panic!("expected one segment, got {kept:?}")
    };
    assert_near(start[0], -4.0);
    assert_near(end[0], 4.0);
}

#[test]
fn a_curve_away_from_the_region_is_removed() {
    let line = PlanarCurve::Segment {
        start: [-9.0, 6.0],
        end: [9.0, 6.0],
    };
    assert!(line.clip(&[disc([0.0; 2], 5.0)], TOL).is_empty());
    assert!(
        arc([1.0; 2], 0.0, TAU)
            .clip(&[left_of(-2.0)], TOL)
            .is_empty()
    );
}

#[test]
fn a_curve_on_a_border_stays() {
    let line = PlanarCurve::Segment {
        start: [2.0, 0.0],
        end: [2.0, 5.0],
    };
    assert_eq!(line.clip(&[left_of(2.0)], TOL), std::slice::from_ref(&line));
    let circle = arc([2.0; 2], 0.0, TAU);
    assert_eq!(
        circle.clip(&[disc([0.0; 2], 2.0)], TOL),
        std::slice::from_ref(&circle)
    );
}

#[test]
fn a_circle_cut_by_a_line_stays_an_arc() {
    let kept = arc([2.0; 2], PI, TAU).clip(&[left_of(1.0)], TOL);
    // The start of the circle is inside, thus the kept part has two pieces.
    assert_near(sweeps(&kept).iter().sum(), TAU - 2.0 * FRAC_PI_3);
    let clockwise = arc([2.0; 2], FRAC_PI_2, -PI).clip(&[left_of(0.0)], TOL);
    assert!(clockwise.is_empty(), "{clockwise:?}");
}

#[test]
fn two_circles_cut_each_other_at_their_common_points() {
    let kept = arc([2.0; 2], -PI, TAU).clip(&[disc([2.0, 0.0], 2.0)], TOL);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_near(sweeps(&kept)[0], 2.0 * FRAC_PI_3);
}

#[test]
fn an_ellipse_is_cut_at_the_disc() {
    let kept = arc([3.0, 1.0], -FRAC_PI_2, TAU).clip(&[disc([0.0; 2], 2.0)], TOL);
    assert_eq!(kept.len(), 3, "{kept:?}");
    let ends = kept.iter().filter_map(|curve| match curve {
        PlanarCurve::Arc(arc) => Some(arc.point_at(arc.end())),
        _ => None,
    });
    let cut_ends = ends.filter(|p| p[1].abs() < 0.999);
    assert!(cut_ends.clone().count() >= 2);
    for point in cut_ends {
        assert_near(point[0].hypot(point[1]), 2.0);
    }
}

#[test]
fn a_path_can_leave_and_come_back() {
    let path = PlanarCurve::Path(vec![[0.0, 0.0], [2.0, 1.0], [0.0, 2.0], [-1.0, 3.0]]);
    let kept = path.clip(&[left_of(1.0)], TOL);
    let expected = [
        PlanarCurve::Path(vec![[0.0, 0.0], [1.0, 0.5]]),
        PlanarCurve::Path(vec![[1.0, 1.5], [0.0, 2.0], [-1.0, 3.0]]),
    ];
    assert_eq!(kept, expected);
}
