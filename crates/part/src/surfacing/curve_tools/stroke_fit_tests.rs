// SPDX-License-Identifier: GPL-2.0-only
use super::stroke_fit::{StrokeFit, fit_stroke};
use crate::vec3;

fn wave(count: usize) -> Vec<[f64; 3]> {
    let place = |step: usize| {
        let x = 6.0 * step as f64 / (count - 1) as f64;
        [x, x.sin(), 0.0]
    };
    (0..count).map(place).collect()
}

const WANTED: StrokeFit = StrokeFit {
    degree: 3,
    tolerance: 0.01,
    max_spans: 20,
};

#[test]
fn spans_are_added_until_the_curve_is_near_enough() {
    let samples = wave(80);
    let (curve, distance) = fit_stroke(&samples, WANTED).unwrap();
    assert!(distance <= 0.01, "{distance}");
    let spans = curve.control_points.len() - curve.degree;
    let fewer = StrokeFit {
        max_spans: spans - 1,
        ..WANTED
    };
    let (_, distance) = fit_stroke(&samples, fewer).unwrap();
    assert!(distance > 0.01, "{spans} spans are not the fewest");
    let ends = [curve.eval(0.0), curve.eval(1.0)];
    assert!(vec3::dist(ends[0], samples[0]) < 1e-9 && vec3::dist(ends[1], samples[79]) < 1e-9);
}

#[test]
fn the_largest_number_of_spans_is_a_limit() {
    let limit = StrokeFit {
        tolerance: 1e-9,
        max_spans: 2,
        ..WANTED
    };
    let (curve, distance) = fit_stroke(&wave(80), limit).unwrap();
    assert!(curve.control_points.len() <= 5 && distance > 1e-9);
}

#[test]
fn few_samples_lower_the_degree_and_two_are_refused() {
    let samples = [[0.0; 3], [1.0, 1.0, 0.0], [2.0, 0.0, 0.0]];
    let (curve, distance) = fit_stroke(
        &samples,
        StrokeFit {
            degree: 7,
            ..WANTED
        },
    )
    .unwrap();
    assert_eq!(curve.degree, 2);
    assert!(distance < 1e-9);
    assert!(fit_stroke(&samples[..2], WANTED).is_err());
    assert!(fit_stroke(&[[1.0; 3]; 5], WANTED).is_err());
}

#[test]
fn each_degree_of_the_panel_makes_a_curve() {
    for degree in [1, 2, 3, 5, 7] {
        let (curve, _) = fit_stroke(&wave(40), StrokeFit { degree, ..WANTED }).unwrap();
        assert_eq!(curve.degree, degree);
    }
}
