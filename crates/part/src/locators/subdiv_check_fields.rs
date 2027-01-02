// SPDX-License-Identifier: GPL-2.0-only
//! The switches, the numbers and the list of Subdiv Check Model (#4405).

use super::{
    LocatorOptions,
    list_field::ListField,
    number_field::{MOST_DEGREE, NumberField, SHORT_EDGE},
    subdiv_check::{CageCheck, CageMark},
};

pub(super) const LEAST_VALENCE: NumberField = NumberField {
    id: "leastValence",
    label: "Minimum Valence",
    usual: 2.0,
    limits: [2.0, 20.0],
    ..MOST_DEGREE
};
pub(super) const LEAST_SIDES: NumberField = NumberField {
    id: "leastSides",
    label: "Minimum Sides",
    usual: 5.0,
    limits: [3.0, 64.0],
    ..MOST_DEGREE
};
pub(super) const CV_TOLERANCE: NumberField = NumberField {
    id: "cvTolerance",
    label: "CV Tolerance",
    usual: 0.08,             // tol:input-range — 0.8 mm, the usual value of the tool
    limits: [0.000_1, 10.0], // tol:input-range — 0.001 to 100 mm
    ..SHORT_EDGE
};
pub(super) const EDGE_TOLERANCE: NumberField = NumberField {
    id: "cageEdgeTolerance",
    label: "Short Edges Tolerance",
    usual: 1.0,
    limits: [0.000_1, 100.0], // tol:input-range — 0.001 to 1000 mm
    ..SHORT_EDGE
};

const NUMBERS: [&NumberField; 4] = [&LEAST_VALENCE, &LEAST_SIDES, &CV_TOLERANCE, &EDGE_TOLERANCE];

pub(super) fn cage_number(id: &str) -> Option<&'static NumberField> {
    NUMBERS.into_iter().find(|field| field.id == id)
}

/// The bodies that the tool examines.
pub(super) const FORMS: ListField = ListField {
    id: "checkedForms",
    label: "Objects",
    options: &["Picked", "Visible"],
    usual: 1,
};

/// Whether `item` is a switch of the window.
pub(super) fn is_cage_switch(item: &str) -> bool {
    CageCheck::ALL.iter().any(|check| check.field() == item)
}

impl CageCheck {
    pub(super) const ALL: [Self; 5] = [
        Self::StarPoints,
        Self::Triangles,
        Self::FacesBySides,
        Self::OverlappingCvs,
        Self::ShortEdges,
    ];

    pub(super) fn field(self) -> &'static str {
        match self {
            Self::StarPoints => "checkStarPoints",
            Self::Triangles => "checkTriangles",
            Self::FacesBySides => "checkFaceSides",
            Self::OverlappingCvs => "checkOverlappingCvs",
            Self::ShortEdges => "checkCageEdges",
        }
    }

    /// The name of the check in the window; example: `CageCheck::Triangles.label()`.
    pub fn label(self) -> &'static str {
        match self {
            Self::StarPoints => "Star Points",
            Self::Triangles => "Triangles",
            Self::FacesBySides => "Faces By Sides",
            Self::OverlappingCvs => "Overlapping CVs",
            Self::ShortEdges => "Short Edges",
        }
    }

    /// How the view marks a fault. The colors and the shapes are all different.
    pub(super) fn mark(self) -> CageMark {
        let (name, color, ring) = match self {
            Self::StarPoints => ("Magenta square", [0.95, 0.2, 0.9, 1.0], Some(4)),
            Self::Triangles => ("Yellow outline", [0.98, 0.85, 0.1, 1.0], None),
            Self::FacesBySides => ("Blue outline", [0.2, 0.45, 1.0, 1.0], None),
            Self::OverlappingCvs => ("Red circle", [0.95, 0.15, 0.15, 1.0], Some(12)),
            Self::ShortEdges => ("Orange line", [1.0, 0.5, 0.05, 1.0], None),
        };
        CageMark { name, color, ring }
    }

    /// The number that is the limit of the check.
    pub(super) fn limit(self) -> Option<&'static NumberField> {
        match self {
            Self::StarPoints => Some(&LEAST_VALENCE),
            Self::Triangles => None,
            Self::FacesBySides => Some(&LEAST_SIDES),
            Self::OverlappingCvs => Some(&CV_TOLERANCE),
            Self::ShortEdges => Some(&EDGE_TOLERANCE),
        }
    }

    pub(super) fn is_on(self, options: &LocatorOptions) -> bool {
        let switched = options.switched.get(self.field()).copied();
        switched.unwrap_or(self == Self::Triangles)
    }
}
