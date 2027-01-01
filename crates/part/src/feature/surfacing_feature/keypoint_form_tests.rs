// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{feature::surfacing_feature::KeypointShape, vec3::dist};

fn circle(radius: f64) -> NurbsCurve3D {
    let shape = KeypointShape::Circle {
        center: [0.0; 3],
        normal: [0.0, 0.0, 1.0],
        radius,
    };
    shape.curve().unwrap()
}

#[test]
fn a_circle_gets_the_spans_that_it_needs() {
    let form = KeypointForm {
        degree: 6,
        spans: 1,
    };
    let made = form.of(&circle(5.0)).unwrap();
    assert_eq!(made.degree, 6);
    assert!(made.control_points.len() > 7, "{made:?}");
    for step in 0..=100 {
        let radius = dist(made.eval(f64::from(step) / 100.0), [0.0; 3]);
        assert!((radius - 5.0).abs() <= LARGEST_DEVIATION_CM, "{radius}");
    }
}

#[test]
fn a_larger_number_of_spans_stays() {
    let form = KeypointForm {
        degree: 5,
        spans: 12,
    };
    let made = form.of(&circle(1.0)).unwrap();
    assert_eq!(made.control_points.len(), 17);
}

#[test]
fn a_form_that_cannot_follow_the_curve_is_refused() {
    let form = KeypointForm {
        degree: 2,
        spans: 1,
    };
    let refused = form.of(&circle(1.0e6)).unwrap_err();
    assert!(refused.contains("degree 2"), "{refused}");
}
