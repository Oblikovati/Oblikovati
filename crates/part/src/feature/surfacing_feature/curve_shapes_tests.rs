// SPDX-License-Identifier: GPL-2.0-only
//! The keypoints of each shape (#4405).
use super::*;

/// The angle in degrees of each keypoint after the center, which is the origin.
fn angles(shape: KeypointShape) -> Vec<f64> {
    let places = shape.keypoints().unwrap();
    assert!(vec3::norm(places[0]) < 1e-9, "center {:?}", places[0]);
    let angle = |at: &[f64; 3]| at[1].atan2(at[0]).to_degrees().rem_euclid(360.0).round();
    places[1..].iter().map(angle).collect()
}

fn arc(sweep: f64) -> KeypointShape {
    let at = |angle: f64| [angle.to_radians().cos(), angle.to_radians().sin(), 0.0];
    KeypointShape::Arc {
        start: at(0.0),
        middle: at(sweep / 2.0),
        end: at(sweep),
    }
}

#[test]
fn an_arc_has_the_quarters_that_its_sweep_goes_past() {
    assert_eq!(angles(arc(200.0)), [0.0, 200.0, 100.0, 90.0, 180.0]);
    assert_eq!(angles(arc(60.0)), [0.0, 60.0, 30.0]);
    assert_eq!(angles(arc(180.0)), [0.0, 180.0, 90.0], "one place at 90");
}

#[test]
fn a_circle_has_its_start_and_three_quarters() {
    let circle = KeypointShape::Circle {
        center: [0.0; 3],
        normal: [0.0, 0.0, 1.0],
        radius: 2.0,
    };
    let start = circle.curve().unwrap().eval(0.0);
    let places = circle.keypoints().unwrap();
    assert_eq!(places.len(), 5);
    assert!(vec3::dist(places[1], start) < 1e-9, "{places:?}, {start:?}");
}

#[test]
fn a_half_ellipse_has_no_keypoint_after_its_end() {
    let ellipse = KeypointShape::Ellipse {
        points: [[2.0, 0.0, 0.0], [-2.0, 0.0, 0.0]],
        by_ends: true,
        normal: [0.0, 0.0, 1.0],
        ratio: 0.5,
        sweep: 180.0,
    };
    assert_eq!(angles(ellipse), [0.0, 180.0, 90.0]);
}

#[test]
fn a_line_of_degree_three_stays_straight_and_even() {
    let line = KeypointShape::Line {
        start: [0.0; 3],
        end: [9.0, 0.0, 0.0],
        degree: 3,
    };
    let curve = line.curve().unwrap();
    assert_eq!((curve.degree, curve.control_points.len()), (3, 4));
    assert!(vec3::dist(curve.eval(0.25), [2.25, 0.0, 0.0]) < 1e-12);
    assert_eq!(line.keypoints().unwrap().len(), 3);
}

/// The record of a line of degree 1 is the same as before lines had a degree.
#[test]
fn only_a_higher_degree_is_in_the_record() {
    let line = |degree: usize| KeypointShape::Line {
        start: [0.0; 3],
        end: [1.0, 0.0, 0.0],
        degree,
    };
    let record = |degree: usize| serde_json::to_string(&line(degree)).unwrap();
    assert!(!record(1).contains("degree"), "{}", record(1));
    assert!(record(3).contains("degree"), "{}", record(3));
}
