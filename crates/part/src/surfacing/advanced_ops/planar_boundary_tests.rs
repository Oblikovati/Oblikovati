// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn line(points: [[f64; 3]; 2]) -> NurbsCurve3D {
    NurbsCurve3D::from_cvs(1, points.to_vec(), None).unwrap()
}

/// The sides of a square of 1 cm, with one corner at the height `lift`.
fn square(lift: f64) -> Vec<NurbsCurve3D> {
    let [a, b, c, d] = [[0.0; 3], [1.0, 0.0, 0.0], [1.0, 1.0, lift], [0.0, 1.0, 0.0]];
    [[a, b], [b, c], [c, d], [d, a]].map(line).to_vec()
}

#[test]
fn a_boundary_in_one_plane_is_permitted() {
    assert_eq!(require_planar(&square(0.0)), Ok(()));
    assert_eq!(require_planar(&square(0.001)), Ok(()));
}

#[test]
fn a_boundary_out_of_its_plane_is_refused_with_its_distance() {
    let error = require_planar(&square(0.4)).unwrap_err();
    assert!(error.contains("mm away from its plane"), "{error}");
    assert!(error.contains("expected planar curves"), "{error}");
}
