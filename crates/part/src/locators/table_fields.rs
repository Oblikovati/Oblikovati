// SPDX-License-Identifier: GPL-2.0-only
//! The numbers of Deviation Table and of Deviation Panel (#4405).

use super::number_field::{ANGLE_LIMIT, GAP_LIMIT, NumberField, RATIO_LIMIT};
use oblikovati_foundation::Dimension;

/// The digits after the point in the texts of a locator. Without a value the document tells them.
pub(super) const PRECISION: NumberField = NumberField {
    id: "precision",
    label: "Precision",
    dimension: Dimension::Unitless,
    is_count: true,
    usual: 4.0,
    limits: [0.0, 6.0],
};
/// The part of the largest number of needles that a comb has.
pub(super) const DENSITY: NumberField = NumberField {
    id: "combDensity",
    label: "Min Comb Density",
    is_count: false,
    usual: 0.2,
    limits: [0.01, 1.0],
    ..PRECISION
};

/// The band of each continuity has the differences that the user looks for. Its usual minimum is the
/// tolerance, thus the places that pass are outside the band.
pub(super) const BANDS: [[&NumberField; 2]; 3] = [
    [
        &NumberField {
            id: "leastGap",
            label: "Min Gap G0",
            limits: [0.0, 1.0e5], // tol:input-range — 0 to 1 km
            ..GAP_LIMIT
        },
        &NumberField {
            id: "mostGap",
            label: "Max Gap G0",
            usual: f64::INFINITY,
            limits: [0.0, 1.0e5], // tol:input-range — 0 to 1 km
            ..GAP_LIMIT
        },
    ],
    [
        &NumberField {
            id: "leastAngle",
            label: "Min Angle G1",
            ..ANGLE_LIMIT
        },
        &NumberField {
            id: "mostAngle",
            label: "Max Angle G1",
            usual: std::f64::consts::FRAC_PI_2,
            ..ANGLE_LIMIT
        },
    ],
    [
        &NumberField {
            id: "leastCurvature",
            label: "Min Curvature G2",
            ..RATIO_LIMIT
        },
        &NumberField {
            id: "mostCurvature",
            label: "Max Curvature G2",
            usual: 1.0,
            ..RATIO_LIMIT
        },
    ],
];

const OTHERS: [&NumberField; 2] = [&PRECISION, &DENSITY];

/// The field of the table or of the panel with this identity.
pub(super) fn table_field(id: &str) -> Option<&'static NumberField> {
    let bands = BANDS.into_iter().flatten();
    bands.chain(OTHERS).find(|field| field.id == id)
}
