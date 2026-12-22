// SPDX-License-Identifier: GPL-2.0-only
use crate::{StandardToleranceRow, ToleranceFormat};
use oblikovati_api::types::{
    MODEL_VALUE_LOWER, MODEL_VALUE_MEDIAN, MODEL_VALUE_UPPER, TOLERANCE_DEFAULT,
    TOLERANCE_LIMITS_FITS_STACKED,
};

#[test]
fn iso_fits_and_tolerance_formatting_round_trip() {
    let band = ToleranceFormat::fit_band(50.0, "H7").unwrap();
    assert!((band.upper_mm - 0.025).abs() < 1e-12);
    assert_eq!(band.lower_mm, 0.0);
    assert!(ToleranceFormat::is_fit_tolerance(
        TOLERANCE_LIMITS_FITS_STACKED
    ));
    assert!(!ToleranceFormat::is_fit_tolerance(TOLERANCE_DEFAULT));
    let tol = ToleranceFormat::resolve_fit_tolerance(5.0, 1.0, "H7", "g6").unwrap();
    assert!((ToleranceFormat::tolerance_offset(&tol, MODEL_VALUE_UPPER) - 0.0025).abs() < 1e-12);
    assert_eq!(
        ToleranceFormat::tolerance_offset(&tol, MODEL_VALUE_LOWER),
        0.0
    );
    assert!((ToleranceFormat::tolerance_offset(&tol, MODEL_VALUE_MEDIAN) - 0.00125).abs() < 1e-12);
    let rows = vec![
        StandardToleranceRow {
            precision: 0,
            tolerance: "0.5".into(),
        },
        StandardToleranceRow {
            precision: 2,
            tolerance: "0.05".into(),
        },
    ];
    let encoded = ToleranceFormat::format_standard_tolerance_rows(&rows);
    assert_eq!(encoded, "0=0.5;0.12=0.05");
    assert_eq!(
        ToleranceFormat::standard_tolerance_for_precision(&encoded, 2).as_deref(),
        Some("0.05")
    );
}
