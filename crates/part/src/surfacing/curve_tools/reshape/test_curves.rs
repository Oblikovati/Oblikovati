// SPDX-License-Identifier: GPL-2.0-only
//! The curves of the tests of this module.
use crate::surfacing::curves::NurbsCurve3D;
use crate::vec3;

pub(super) fn curve(points: &[[f64; 3]]) -> NurbsCurve3D {
    let degree = (points.len() - 1).min(3);
    NurbsCurve3D::from_cvs(degree, points.to_vec(), None).expect("test curve")
}

pub(super) fn bow() -> NurbsCurve3D {
    curve(&[[0.0; 3], [1.0, 1.0, 0.0], [2.0, 1.0, 0.5], [3.0, 0.0, 0.0]])
}

pub(super) fn ends(curve: &NurbsCurve3D) -> [[f64; 3]; 2] {
    super::open_ends(curve).expect("test curve is open")
}

#[track_caller]
pub(super) fn assert_at(found: [f64; 3], expected: [f64; 3]) {
    let gap = vec3::dist(found, expected);
    assert!(gap < 1e-9, "{found:?} != {expected:?}");
}
