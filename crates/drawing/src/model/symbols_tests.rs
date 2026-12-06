// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn characteristic_line_symbols_fit_inside_an_eight_millimetre_cell() {
    for (characteristic, count) in [
        (CHARACTERISTIC_POSITION, 26),
        (CHARACTERISTIC_CIRCULARITY, 24),
        (CHARACTERISTIC_CONCENTRICITY, 48),
        (CHARACTERISTIC_STRAIGHTNESS, 1),
        (CHARACTERISTIC_FLATNESS, 4),
        (CHARACTERISTIC_PERPENDICULARITY, 2),
        (CHARACTERISTIC_PARALLELISM, 2),
        (CHARACTERISTIC_ANGULARITY, 2),
    ] {
        let lines = characteristic_glyph(characteristic, [0., 0.], 2.2);
        assert_eq!(lines.len(), count);
        assert!(lines.into_iter().flatten().flatten().all(|p| p.abs() < 4.));
    }
}
