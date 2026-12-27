// SPDX-License-Identifier: GPL-2.0-only
//! Section lining: parallel lines at 45 degrees inside the borders of the cut faces.

use crate::tolerances::GEOM_EPS;
use oblikovati_foundation::PlanarCurve;
use std::f64::consts::FRAC_1_SQRT_2;

const SPACING_MM: f64 = 2.5;
/// A larger face gets a larger spacing, so that a very large scale stays affordable.
const MOST_LINES: f64 = 1024.0;

/// The even-odd rule finds the material: a line enters it at each odd border and leaves it at
/// each even border, thus holes and bodies in holes need no special case.
pub(super) fn hatch(borders: &[PlanarCurve]) -> Vec<PlanarCurve> {
    let chords = rotated_chords(borders);
    let levels = chords.iter().flatten().map(|p| p[1]);
    let (low, high) = (
        levels.clone().fold(f64::INFINITY, f64::min),
        levels.fold(f64::NEG_INFINITY, f64::max),
    );
    if high - low <= GEOM_EPS {
        return Vec::new();
    }
    let spacing = SPACING_MM.max((high - low) / MOST_LINES);
    // The lines are on fixed places of the sheet, thus faces of one cut have the same lining.
    let (first, last) = ((low / spacing).ceil(), (high / spacing).floor());
    (0..=(last - first).max(-1.0) as i64)
        .flat_map(|step| line_at(&chords, (first + step as f64) * spacing))
        .collect()
}

fn rotated_chords(borders: &[PlanarCurve]) -> Vec<[[f64; 2]; 2]> {
    borders
        .iter()
        .flat_map(|border| {
            let points = border.display_points(crate::DISPLAY_MESH.chord_error);
            points.windows(2).map(|p| [p[0], p[1]]).collect::<Vec<_>>()
        })
        .map(|chord| chord.map(along_and_across))
        .collect()
}

fn line_at(chords: &[[[f64; 2]; 2]], level: f64) -> Vec<PlanarCurve> {
    let mut stops: Vec<f64> = chords
        .iter()
        .filter(|[a, b]| (a[1] <= level) != (b[1] <= level))
        .map(|[a, b]| a[0] + (level - a[1]) / (b[1] - a[1]) * (b[0] - a[0]))
        .collect();
    stops.sort_by(f64::total_cmp);
    stops
        .as_chunks::<2>()
        .0
        .iter()
        .filter(|[from, to]| to - from > GEOM_EPS)
        .map(|stops| {
            let [start, end] = stops.map(|along| on_sheet([along, level]));
            PlanarCurve::Segment { start, end }
        })
        .collect()
}

fn along_and_across([x, y]: [f64; 2]) -> [f64; 2] {
    [(x + y) * FRAC_1_SQRT_2, (y - x) * FRAC_1_SQRT_2]
}

fn on_sheet([along, across]: [f64; 2]) -> [f64; 2] {
    [
        (along - across) * FRAC_1_SQRT_2,
        (along + across) * FRAC_1_SQRT_2,
    ]
}
