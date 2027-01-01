// SPDX-License-Identifier: GPL-2.0-only
use super::*;

const WAVE: [[f64; 3]; 8] = [
    [0.0, 0.0, 0.0],
    [1.0, 2.0, 0.0],
    [2.0, 2.0, 1.0],
    [3.0, 0.0, 1.0],
    [4.0, -2.0, 0.0],
    [5.0, -2.0, 0.0],
    [6.0, 0.0, 0.0],
    [7.0, 1.0, 0.0],
];

fn wave(inner: &[f64]) -> NurbsCurve3D {
    let points = WAVE[..inner.len() + 4].to_vec();
    NurbsCurve3D::from_explicit(3, points, None, clamped(3, inner)).unwrap()
}

fn rebuilt(source: &NurbsCurve3D, method: RebuildType, tolerance: f64) -> NurbsCurve3D {
    let refit = CurveRefit {
        method,
        tolerance,
        smoothing: false,
    };
    refit_curve(source, None, &refit).unwrap()
}

fn spans(curve: &NurbsCurve3D) -> usize {
    compress_knots(&curve.knots).0.len() - 1
}

#[test]
fn even_knots_keep_the_ends_and_refuse_too_few_points() {
    let source = wave(&[0.2, 0.2, 0.7]);
    let method = |degree, cvs| RebuildType::UniformKnots { degree, cvs };
    let made = rebuilt(&source, method(Some(3), Some(7)), 0.1);
    assert_eq!((made.degree, spans(&made)), (3, 4));
    assert_eq!(made.knots[4..7], [0.25, 0.5, 0.75]);
    assert!(vec3::dist(made.eval(0.0), WAVE[0]) < 1e-12);
    assert!(vec3::dist(made.eval(1.0), WAVE[6]) < 1e-12);
    assert!(
        vec3::dist(made.d1(0.0), source.d1(0.0)) < 1e-9,
        "the tangent"
    );
    let refit = CurveRefit {
        method: method(Some(5), Some(5)),
        tolerance: 0.1,
        smoothing: false,
    };
    let error = refit_curve(&source, None, &refit).unwrap_err();
    assert_eq!(error, "Not enough CVs for the degree");
}

/// A curve that has more knots than its shape needs loses only those.
#[test]
fn fewer_spans_keep_the_shape_within_the_tolerance() {
    let simple = wave(&[0.5]);
    let full = [0.1, 0.3, 0.6, 0.8]
        .iter()
        .fold(simple.clone(), |curve, knot| {
            super::super::insert_curve_knot(&curve, *knot, 1).unwrap()
        });
    assert_eq!(spans(&full), 6);
    let made = rebuilt(&full, RebuildType::ReduceSpans {}, 1e-6);
    assert_eq!(spans(&made), 2);
    assert!(distance_from(&simple, &made) <= 1e-6);
    let rough = rebuilt(&full, RebuildType::ReduceSpans {}, 100.0);
    assert_eq!(spans(&rough), 1);
}

#[test]
fn multiple_knots_become_single_knots() {
    let made = rebuilt(&wave(&[0.5, 0.5, 0.8]), RebuildType::DelMultiKnots {}, 0.1);
    assert_eq!(made.knots[4..made.knots.len() - 4], [0.5, 0.8]);
}

#[test]
fn curvature_stops_at_the_tolerance_or_at_the_limit() {
    let source = wave(&[0.2, 0.4, 0.6, 0.8]);
    let with = |limit, tolerance| {
        let made = rebuilt(
            &source,
            RebuildType::Curvature { degree: 3, limit },
            tolerance,
        );
        (spans(&made), distance_from(&source, &made))
    };
    let (few, far) = with(SpanLimit::Absolute(2), 0.001);
    assert!(few <= 2 && far > 0.001, "{few} spans, {far} cm");
    let (more, near) = with(SpanLimit::Relative(10.0), 0.01);
    assert!(more > 2 && near <= 0.01, "{more} spans, {near} cm");
}

#[test]
fn matched_knots_are_those_of_an_open_reference() {
    let refit = CurveRefit {
        method: RebuildType::MatchKnots {},
        tolerance: 0.1,
        smoothing: false,
    };
    let source = wave(&[0.5]);
    let reference = wave(&[0.1, 0.6]);
    let made = refit_curve(&source, Some(&reference), &refit).unwrap();
    assert_eq!(made.knots, reference.knots);
    assert!(refit_curve(&source, None, &refit).is_err());
    let mut ring = reference;
    ring.control_points[5] = ring.control_points[0];
    assert!(refit_curve(&source, Some(&ring), &refit).is_err());
}

#[test]
fn smoothing_makes_the_control_polygon_more_even() {
    let source = wave(&[0.2, 0.4, 0.6, 0.8]);
    let bend = |smoothing| {
        let refit = CurveRefit {
            method: RebuildType::DelMultiKnots {},
            tolerance: 0.1,
            smoothing,
        };
        let made = refit_curve(&source, None, &refit).unwrap();
        let points = made.control_points.windows(3);
        let bends = points.map(|at| {
            let middle = vec3::scale(vec3::add(at[0], at[2]), 0.5);
            vec3::dist(middle, at[1]).powi(2)
        });
        bends.sum::<f64>()
    };
    assert!(bend(true) < bend(false));
}
