// SPDX-License-Identifier: GPL-2.0-only
//! Values of ISO 286-2 for holes.

use super::iso_fits::{HOLE_FITS, hole_deviations_mm};

fn micrometres(class: &str, size_mm: f64) -> [i64; 2] {
    let found = hole_deviations_mm(class, size_mm);
    let found = found.unwrap_or_else(|| panic!("{class} at {size_mm} mm"));
    found.map(|limit| (limit * 1e4).round() as i64)
}

#[test]
fn a_hole_has_the_limits_of_the_standard() {
    // The unit is a tenth of a micrometre, because JS has half micrometres.
    assert_eq!(micrometres("H7", 20.0), [210, 0]);
    assert_eq!(micrometres("H8", 80.0), [460, 0]);
    assert_eq!(micrometres("G7", 25.0), [280, 70]);
    assert_eq!(micrometres("F8", 50.0), [640, 250]);
    assert_eq!(micrometres("JS7", 30.0), [105, -105]);
}

#[test]
fn a_size_outside_the_standard_has_no_limits() {
    assert!(
        HOLE_FITS
            .iter()
            .all(|class| hole_deviations_mm(class, 500.0).is_some())
    );
    assert_eq!(hole_deviations_mm("H7", 500.1), None);
    assert_eq!(hole_deviations_mm("H7", 0.0), None);
    assert_eq!(hole_deviations_mm("Z9", 20.0), None);
}
