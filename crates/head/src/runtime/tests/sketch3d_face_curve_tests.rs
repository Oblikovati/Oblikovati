// SPDX-License-Identifier: GPL-2.0-only
//! The fit points of a curve on a face (#4430).

use super::{EQUAL_POINTS, face_curve_parameters};

#[test]
fn two_equal_points_in_sequence_make_no_curve() {
    let at = |uv: &str| ([0.0; 3], format!("uv:{uv}"));
    let fits = face_curve_parameters(&[at("0,0"), at("1,2"), at("0,0")]);
    assert_eq!(fits, Ok(vec![0.0, 0.0, 1.0, 2.0, 0.0, 0.0]));
    let same = face_curve_parameters(&[at("0,0"), at("1,2"), at("1,2")]);
    assert_eq!(same, Err(EQUAL_POINTS.into()));
    assert!(face_curve_parameters(&[at("0,0")]).is_err());
}
