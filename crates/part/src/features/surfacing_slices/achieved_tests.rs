// SPDX-License-Identifier: GPL-2.0-only
//! The distance of a rebuilt surface from its source, for flat surfaces with known distances (#4405).
use super::achieved::largest_distance;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;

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
