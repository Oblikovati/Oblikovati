// SPDX-License-Identifier: GPL-2.0-only

use crate::UiScaleOptions;

#[test]
fn ui_scale_clamps_finite_bounds_and_rejects_non_finite() {
    let clamped = UiScaleOptions::new(0.1, 9.0).unwrap();
    assert_eq!(clamped.font(), 0.5);
    assert_eq!(clamped.saved_font(), Some(0.5));
    assert_eq!(clamped.icon(), 2.5);
    assert!(UiScaleOptions::new(f32::NAN, 1.0).is_err());
    assert!(UiScaleOptions::new(1.0, f32::INFINITY).is_err());
}

#[test]
fn ui_scale_from_stored_treats_non_positive_as_automatic_and_default_icon() {
    let auto = UiScaleOptions::from_stored(0.0, 0.0).unwrap();
    assert_eq!(auto.saved_font(), None);
    assert_eq!(auto.font(), 1.0);
    assert_eq!(auto.icon(), 1.0);
    let explicit = UiScaleOptions::from_stored(1.25, 1.75).unwrap();
    assert_eq!(explicit.saved_font(), Some(1.25));
    assert_eq!(explicit.icon(), 1.75);
}
