// SPDX-License-Identifier: GPL-2.0-only
//! The distance of a rebuilt surface from its source, for flat surfaces with known distances (#4405).
use super::{achieved::largest_distance, achieved_curve::largest_curve_distance};
use crate::surfacing::{NurbsCurve3D, primary_surfaces::NurbsSurfacePatch};

/// A flat 6 x 2 cm surface at height `z`. The middle of its U domain is at `middle`.
fn plate(middle: f64, z: f64) -> NurbsSurfacePatch {
    let points = [0.0, middle, 6.0].map(|x| vec![[x, 0.0, z], [x, 2.0, z]]);
    let (u, v) = (vec![0.0, 0.0, 0.5, 1.0, 1.0], vec![0.0, 0.0, 1.0, 1.0]);
    NurbsSurfacePatch::new(1, 1, u, v, points.to_vec(), None).unwrap()
}

#[test]
fn the_distance_is_to_the_surface_and_not_to_the_same_parameters() {
    let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-9, "{a}, expected {b}");
    near(largest_distance(&plate(3.0, 0.0), &plate(5.0, 0.0)), 0.0);
    near(largest_distance(&plate(3.0, 0.0), &plate(5.0, 1.0)), 1.0);
}

/// A line of 6 cm in two spans at height `z`. The middle of its domain is at `middle`.
fn bar(middle: f64, z: f64) -> NurbsCurve3D {
    let points = [0.0, middle, 6.0].map(|x| [x, 0.0, z]);
    NurbsCurve3D::from_cvs(1, points.to_vec(), None).unwrap()
}

#[test]
fn the_distance_is_to_the_curve_and_not_to_the_same_parameter() {
    let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-9, "{a}, expected {b}");
    near(largest_curve_distance(&bar(3.0, 0.0), &bar(5.0, 0.0)), 0.0);
    near(largest_curve_distance(&bar(3.0, 0.0), &bar(5.0, 1.0)), 1.0);
}

/// The place with the same parameter is on the first turn, but the nearest one is on the last.
#[test]
fn the_distance_is_to_the_nearest_turn_of_a_wave() {
    let points = [
        [0.0, 0.0, 0.0],
        [0.0, 9.0, 0.0],
        [1.0, 9.0, 0.0],
        [1.0, 0.0, 0.0],
    ];
    let turns = NurbsCurve3D::from_cvs(1, points.to_vec(), None).unwrap();
    let source = NurbsCurve3D::line([1.5, 0.0, 0.0], [1.5, 2.0, 0.0]);
    let found = largest_curve_distance(&source, &turns);
    assert!((found - 0.5).abs() < 1e-9, "{found} cm, expected 0.5");
}
