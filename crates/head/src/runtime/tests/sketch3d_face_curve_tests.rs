// SPDX-License-Identifier: GPL-2.0-only
//! The double-click and the fit points of a curve on a face (#4430).

use super::{DOUBLE_CLICK_TIME, EQUAL_POINTS, LastPress, face_curve_parameters};
use std::time::{Duration, Instant};

#[test]
fn a_double_click_is_two_near_presses_in_a_short_time() {
    let start = Instant::now();
    let soon = start + Duration::from_millis(100);
    let mut last = LastPress::default();
    assert!(!last.is_doubled_by(start, [10, 10]));
    assert!(last.is_doubled_by(soon, [12, 9]));
    assert!(!last.is_doubled_by(soon, [12, 9]), "a third press");
    assert!(!last.is_doubled_by(soon, [30, 9]), "a different place");
    let late = soon + DOUBLE_CLICK_TIME * 2;
    assert!(!last.is_doubled_by(late, [30, 9]), "too late");
}

#[test]
fn two_equal_points_in_sequence_make_no_curve() {
    let at = |uv: &str| ([0.0; 3], format!("uv:{uv}"));
    let fits = face_curve_parameters(&[at("0,0"), at("1,2"), at("0,0")]);
    assert_eq!(fits, Ok(vec![0.0, 0.0, 1.0, 2.0, 0.0, 0.0]));
    let same = face_curve_parameters(&[at("0,0"), at("1,2"), at("1,2")]);
    assert_eq!(same, Err(EQUAL_POINTS.into()));
    assert!(face_curve_parameters(&[at("0,0")]).is_err());
}
