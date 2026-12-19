// SPDX-License-Identifier: GPL-2.0-only
//! Pins sketch panel field unit parsing now that it uses the foundation unit registry
//! instead of a local suffix table (PR #4374 review, duplicated unit parsing).

use super::super::sketch_panel_commit::{parse_cm, parse_rad};

// tol:spatial exact decimal conversions; the bound only absorbs one rounding step.
const EPS: f64 = 1e-12;

#[test]
fn panel_length_fields_convert_to_centimetres() {
    assert!(
        (parse_cm("25", 9.0) - 2.5).abs() < EPS,
        "bare number is millimetres"
    );
    assert!((parse_cm("25 mm", 9.0) - 2.5).abs() < EPS);
    assert!((parse_cm("2cm", 9.0) - 2.0).abs() < EPS);
    assert!((parse_cm("1 in", 9.0) - 2.54).abs() < EPS);
    assert!((parse_cm("0.5 m", 9.0) - 50.0).abs() < EPS);
}

#[test]
fn panel_length_fields_fall_back_on_empty_invalid_or_angular_input() {
    assert_eq!(parse_cm("", 9.0), 9.0);
    assert_eq!(parse_cm("abc", 9.0), 9.0);
    assert_eq!(parse_cm("30 deg", 9.0), 9.0);
}

#[test]
fn panel_angle_fields_convert_to_radians() {
    assert!((parse_rad("90 deg", 0.0) - std::f64::consts::FRAC_PI_2).abs() < EPS);
    assert!(
        (parse_rad("1.5", 0.0) - 1.5).abs() < EPS,
        "bare number is radians"
    );
    assert!((parse_rad("2 rad", 0.0) - 2.0).abs() < EPS);
    assert_eq!(parse_rad("5 mm", 0.25), 0.25);
    assert_eq!(parse_rad("", 0.25), 0.25);
}
