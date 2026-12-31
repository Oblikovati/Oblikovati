// SPDX-License-Identifier: GPL-2.0-only
//! The lines that touch two circles (#4405).
use super::{math::build_rational_arc, tangent_line::tangent_line};
use crate::{
    surfacing::curves::NurbsCurve3D,
    vec3::{cross, dist, norm, sub},
};

const X: [f64; 3] = [1.0, 0.0, 0.0];
const Y: [f64; 3] = [0.0, 1.0, 0.0];

fn circle(center: [f64; 3], radius: f64) -> NurbsCurve3D {
    build_rational_arc(center, X, Y, radius, std::f64::consts::TAU).expect("circle")
}

/// The distance of the full line from a center is the radius of a circle that it touches.
fn distance_from(line: &NurbsCurve3D, center: [f64; 3]) -> f64 {
    let [a, b] = [line.eval(0.0), line.eval(1.0)];
    norm(cross(sub(b, a), sub(center, a))) / dist(a, b)
}

#[test]
fn two_separate_circles_have_four_tangent_lines() {
    let centers = [[0.0; 3], [10.0, 1.0, 0.0]];
    let pair = [circle(centers[0], 2.0), circle(centers[1], 3.0)];
    let mut lengths = Vec::new();
    for number in 1..=4 {
        let line = tangent_line(&pair[0], &pair[1], number).expect("tangent line");
        assert!((distance_from(&line, centers[0]) - 2.0).abs() < 1e-9);
        assert!((distance_from(&line, centers[1]) - 3.0).abs() < 1e-9);
        lengths.push(dist(line.eval(0.0), line.eval(1.0)));
    }
    // The inner lines have the length sqrt(d^2 - (r + s)^2), and the outer ones sqrt(d^2 - (r - s)^2).
    for (length, wanted) in lengths.iter().zip([76.0_f64, 76.0, 100.0, 100.0]) {
        assert!((length - wanted.sqrt()).abs() < 1e-9, "{lengths:?}");
    }
    let refusal = tangent_line(&pair[0], &pair[1], 5).expect_err("four lines");
    assert!(refusal.contains("1 to 4"), "{refusal}");
}

#[test]
fn circles_that_cross_have_two_tangent_lines() {
    let pair = [circle([0.0; 3], 2.0), circle([3.0, 0.0, 0.0], 2.0)];
    assert!(tangent_line(&pair[0], &pair[1], 2).is_ok());
    assert!(tangent_line(&pair[0], &pair[1], 3).is_err());
}

#[test]
fn nested_circles_have_no_tangent_line() {
    let pair = [circle([0.0; 3], 5.0), circle([1.0, 0.0, 0.0], 2.0)];
    let refusal = tangent_line(&pair[0], &pair[1], 1).expect_err("nested");
    assert!(refusal.contains("no tangent exists"), "{refusal}");
}

#[test]
fn circles_in_two_planes_are_refused() {
    let pair = [circle([0.0; 3], 2.0), circle([9.0, 0.0, 3.0], 2.0)];
    let refusal = tangent_line(&pair[0], &pair[1], 1).expect_err("two planes");
    assert!(refusal.contains("one plane"), "{refusal}");
}
