// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for proportional falloff curves used by NURBS CV sculpting (#4249).

use super::cv_edit::ProportionalFalloff;

#[test]
fn proportional_falloff_curves_evaluate_expected_weights() {
    assert!((ProportionalFalloff::Linear.weight(2.0, 4.0) - 0.5).abs() < 1e-12);
    assert!((ProportionalFalloff::Smooth.weight(2.0, 4.0) - 0.5).abs() < 1e-12);
    assert!((ProportionalFalloff::Bell.weight(2.0, 4.0) - 0.5).abs() < 1e-12);
    assert_eq!(ProportionalFalloff::Bell.weight(5.0, 4.0), 0.0);
    assert_eq!(ProportionalFalloff::Linear.weight(0.0, 4.0), 1.0);
    assert_eq!(ProportionalFalloff::Linear.weight(0.0, 0.0), 1.0);
    assert_eq!(ProportionalFalloff::Linear.weight(1.0, 0.0), 0.0);
    assert_eq!(ProportionalFalloff::Linear.weight(f64::NAN, 4.0), 0.0);
}
