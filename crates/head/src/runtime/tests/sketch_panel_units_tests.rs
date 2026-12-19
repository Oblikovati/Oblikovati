// SPDX-License-Identifier: GPL-2.0-only
//! Pins sketch panel field unit parsing now that it uses the foundation unit registry
//! instead of a local suffix table (PR #4374 review, duplicated unit parsing).

use super::super::sketch_panel_commit::{parse_cm, parse_rad};
use oblikovati_foundation::{Dimension, UnitsOfMeasure};

// tol:spatial exact decimal conversions; the bound only absorbs one rounding step.
const EPS: f64 = 1e-12;

#[test]
fn panel_length_fields_convert_to_centimetres() {
    let units = UnitsOfMeasure::default();
    assert!((parse_cm("25", &units, 9.0).unwrap() - 2.5).abs() < EPS);
    assert!((parse_cm("25 mm", &units, 9.0).unwrap() - 2.5).abs() < EPS);
    assert!((parse_cm("2cm", &units, 9.0).unwrap() - 2.0).abs() < EPS);
    assert!((parse_cm("1 in", &units, 9.0).unwrap() - 2.54).abs() < EPS);
    assert!((parse_cm("0.5 m", &units, 9.0).unwrap() - 50.0).abs() < EPS);
}

#[test]
fn panel_length_fields_use_active_document_units_and_reject_invalid() {
    let mut imperial = UnitsOfMeasure::default();
    imperial.set_preferred(Dimension::Length, "in").unwrap();
    assert!((parse_cm("1", &imperial, 9.0).unwrap() - 2.54).abs() < EPS);
    assert_eq!(parse_cm("", &imperial, 9.0).unwrap(), 9.0);
    for bad in ["abc", "30 deg", "NaN", "inf"] {
        let err = parse_cm(bad, &imperial, 9.0).unwrap_err();
        assert!(err.contains(bad), "error {err:?} should quote {bad:?}");
    }
}

#[test]
fn panel_angle_fields_parse_bare_numbers_as_document_angle_units() {
    let units = UnitsOfMeasure::default();
    assert!((parse_rad("30", &units, 0.0).unwrap() - 30.0_f64.to_radians()).abs() < EPS);
    assert!((parse_rad("90 deg", &units, 0.0).unwrap() - std::f64::consts::FRAC_PI_2).abs() < EPS);
    assert!((parse_rad("2 rad", &units, 0.0).unwrap() - 2.0).abs() < EPS);
    assert_eq!(parse_rad("", &units, 0.25).unwrap(), 0.25);

    let mut rad_units = UnitsOfMeasure::default();
    rad_units.set_preferred(Dimension::Angle, "rad").unwrap();
    assert!((parse_rad("1.5", &rad_units, 0.0).unwrap() - 1.5).abs() < EPS);
}

#[test]
fn panel_angle_fields_reject_non_finite_and_wrong_dimension() {
    let units = UnitsOfMeasure::default();
    for bad in ["NaN", "inf", "-inf", "5 mm", "1e309"] {
        let err = parse_rad(bad, &units, 0.25).unwrap_err();
        assert!(err.contains(bad), "error {err:?} should quote {bad:?}");
    }
}
