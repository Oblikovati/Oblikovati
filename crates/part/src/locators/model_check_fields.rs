// SPDX-License-Identifier: GPL-2.0-only
//! The numbers and the lists of Check Model (#4405).

use super::{
    LocatorOptions,
    list_field::ListField,
    number_field::{ANGLE_LIMIT, GAP_LIMIT, MOST_DEGREE, NumberField, RATIO_LIMIT, SHORT_EDGE},
};

pub(super) const TINY_SPAN: NumberField = NumberField {
    id: "tinySpanLength",
    label: "Tiny Spans",
    usual: 0.005, // tol:transfer — 0.05 mm
    ..SHORT_EDGE
};
pub(super) const LEAST_RADIUS: NumberField = NumberField {
    id: "leastRadius",
    label: "Minimum Radius of Curvature",
    ..SHORT_EDGE
};
pub(super) const TRIM_GAP: NumberField = NumberField {
    id: "trimBoundaryGap",
    label: "Trimmed-Surface Boundary",
    ..SHORT_EDGE
};
/// How many times the position tolerance a curve can leave its plane.
pub(super) const PLANE_FACTOR: NumberField = NumberField {
    id: "planeFactor",
    label: "Surface or Planar Curve",
    usual: 3.0,
    limits: [1.0, 1000.0],
    ..MOST_DEGREE
};
/// The custom tolerances.
pub(super) const CHECK_GAP: NumberField = NumberField {
    id: "checkGap",
    label: "Max. Gap Distance G0",
    ..GAP_LIMIT
};
pub(super) const CHECK_ANGLE: NumberField = NumberField {
    id: "checkAngle",
    label: "Tangent Angle G1",
    ..ANGLE_LIMIT
};
pub(super) const CHECK_RATIO: NumberField = NumberField {
    id: "checkCurvature",
    label: "Curvature G2",
    ..RATIO_LIMIT
};

const NUMBERS: [&NumberField; 7] = [
    &TINY_SPAN,
    &LEAST_RADIUS,
    &TRIM_GAP,
    &PLANE_FACTOR,
    &CHECK_GAP,
    &CHECK_ANGLE,
    &CHECK_RATIO,
];

pub(super) fn check_number(id: &str) -> Option<&'static NumberField> {
    NUMBERS.into_iter().find(|field| field.id == id)
}

pub(super) const KINDS: ListField = ListField {
    id: "checkedKinds",
    label: "Check",
    options: &["Surfaces", "Curves", "Both"],
    usual: 0,
};
pub(super) const REPORT: ListField = ListField {
    id: "report",
    label: "Report",
    options: &["Errors", "All"],
    usual: 0,
};
pub(super) const DUPLICATES: ListField = ListField {
    id: "duplicateGeometry",
    label: "Duplicate Geometry",
    options: &["Duplicates Within Tolerance", "Copies", "Off"],
    usual: 1,
};

/// The switches that are no check.
pub(super) const CUSTOM: &str = "customTolerances";
pub(super) const ALWAYS_OPEN: &str = "alwaysOpenOptions";

/// The largest differences of two objects that are continuous: a distance in cm, an angle in radians,
/// and a part of the larger curvature.
pub(super) fn check_limits(options: &LocatorOptions) -> [f64; 3] {
    let fields = [&CHECK_GAP, &CHECK_ANGLE, &CHECK_RATIO];
    match options.switched.get(CUSTOM) {
        Some(true) => fields.map(|field| field.of(options)),
        _ => fields.map(|field| field.usual),
    }
}
