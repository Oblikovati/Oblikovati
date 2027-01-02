// SPDX-License-Identifier: GPL-2.0-only
//! The direction at the middle of a curve (#4405).
use super::*;

#[test]
fn the_direction_goes_from_the_start_to_the_end() {
    let line = NurbsCurve3D::from_cvs(1, vec![[0.0; 3], [0.0, 4.0, 0.0]], None).unwrap();
    assert_eq!(middle_of(&line), Some([[0.0, 2.0, 0.0], [0.0, 1.0, 0.0]]));
}
