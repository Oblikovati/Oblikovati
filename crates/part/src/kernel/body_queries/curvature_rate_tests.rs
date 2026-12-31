// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the curvature rates with shapes that have a known one.
use super::*;

fn assert_near(found: f64, expected: f64) {
    assert!(
        (found - expected).abs() < 1.0e-12,
        "{found}, not {expected}"
    );
}

/// The rate of a curve does not change with the speed of its parameter: `x = t + t²`,
/// `z = 2 x³` has a curvature that grows by 12 for each centimeter at its start.
#[test]
fn the_rate_of_a_curve_does_not_come_from_its_parameter() {
    let rate = curve_curvature_rate([[1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 0.0, 12.0]]);
    assert_eq!(rate, Some([0.0, 0.0, 12.0]));
    assert_eq!(curve_curvature_rate([[0.0; 3]; 3]), None);
}

/// A circle with a radius of 2 cm keeps its curvature, also with a parameter that gets faster:
/// the angle is `t + t²`.
#[test]
fn a_circle_has_no_rate() {
    let d1 = [0.0, 2.0, 0.0];
    let d2 = [-2.0, 4.0, 0.0];
    let d3 = [-12.0, -2.0, 0.0];
    let rate = curve_curvature_rate([d1, d2, d3]).unwrap();
    assert_near(norm(rate), 0.0);
}

/// The surface `z = x²/2 + 0.5 x³` with `x = u + v + u²` and `y = v`: the lines of the
/// parameters are not square, and one has a changing speed.
#[test]
fn the_rate_of_a_surface_does_not_come_from_its_parameters() {
    let jet = SurfaceJet {
        first: [[1.0, 0.0, 0.0], [1.0, 1.0, 0.0]],
        second: [[2.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]],
        third: [
            [0.0, 0.0, 9.0],
            [0.0, 0.0, 5.0],
            [0.0, 0.0, 3.0],
            [0.0, 0.0, 3.0],
        ],
    };
    let up = [0.0, 0.0, 1.0];
    let rate = |direction| section_curvature_rate(&jet, up, direction).unwrap();
    assert_near(rate([1.0, 0.0, 0.0]), 3.0);
    assert_near(rate([-1.0, 0.0, 0.0]), -3.0);
    assert_near(rate([0.0, 1.0, 0.0]), 0.0);
}

#[test]
fn a_point_without_a_tangent_plane_has_no_rate() {
    let jet = SurfaceJet {
        first: [[1.0, 0.0, 0.0]; 2],
        second: [[0.0; 3]; 3],
        third: [[0.0; 3]; 4],
    };
    let rate = section_curvature_rate(&jet, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    assert_eq!(rate, None);
}
