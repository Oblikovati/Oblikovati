// SPDX-License-Identifier: GPL-2.0-only
//! Limit deviations against the tables of ISO 286-2.
use crate::ToleranceFormat;

/// Upper and lower deviation in micrometres.
fn band(nominal_mm: f64, class: &str) -> [f64; 2] {
    let band = ToleranceFormat::fit_band(nominal_mm, class).unwrap();
    [band.upper_mm, band.lower_mm].map(|side| (side * 1e4).round() / 10.0)
}

#[test]
fn common_fits_at_fifty_millimetres_agree_with_iso_286() {
    let table = [
        ("H7", [25.0, 0.0]),
        ("h6", [0.0, -16.0]),
        ("g6", [-9.0, -25.0]),
        ("G7", [34.0, 9.0]),
        ("f7", [-25.0, -50.0]),
        ("F8", [64.0, 25.0]),
        ("d9", [-80.0, -142.0]),
        ("js7", [12.5, -12.5]),
        ("JS7", [12.5, -12.5]),
    ];
    for (class, expected) in table {
        assert_eq!(band(50.0, class), expected, "{class}");
    }
}

#[test]
fn the_size_step_includes_its_upper_limit() {
    assert_eq!(band(30.0, "H7"), [21.0, 0.0]);
    assert_eq!(band(30.001, "H7"), [25.0, 0.0]);
}

#[test]
fn an_interference_hole_mirrors_the_shaft() {
    let [upper, lower] = band(50.0, "zc8");
    assert!(lower > 0.0, "a zc shaft is larger than its nominal size");
    assert_eq!(upper - lower, 39.0, "IT8 at 50 mm");
    assert_eq!(band(50.0, "ZC8"), [-lower, -upper]);
}

#[test]
fn an_unknown_class_or_size_is_refused_with_its_value() {
    for class in ["H4", "H12", "H07", "k6", "H", "7"] {
        let error = ToleranceFormat::fit_band(50.0, class).unwrap_err();
        assert!(error.to_string().contains(class), "{error}");
    }
    for nominal in [3.0, 500.1, f64::NAN] {
        let error = ToleranceFormat::fit_band(nominal, "H7").unwrap_err();
        assert!(error.to_string().contains("(3, 500] mm"), "{error}");
    }
}
