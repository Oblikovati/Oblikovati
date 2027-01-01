// SPDX-License-Identifier: GPL-2.0-only
//! The numbers that a user types in the panel of a locator (#4405).

use super::{LocatorOptions, document::refused, pick::amount_text, table_fields::table_field};
use oblikovati_command_core::{PanelControlSpec, PanelValue};
use oblikovati_foundation::{Dimension, DomainError, UnitsOfMeasure};

/// A number with its usual value and its limits. A length is in centimeters.
pub(super) struct NumberField {
    pub(super) id: &'static str,
    pub(super) label: &'static str,
    pub(super) dimension: Dimension,
    /// Only a whole number is correct.
    pub(super) is_count: bool,
    pub(super) usual: f64,
    pub(super) limits: [f64; 2],
}

pub(super) const RADIUS: NumberField = NumberField {
    id: "checkRadius",
    label: "Check Radius",
    dimension: Dimension::Length,
    is_count: false,
    usual: 1.0,
    limits: [0.000_1, 1000.0], // tol:input-range — 0.001 mm to 10 m
};
pub(super) const SAMPLES: NumberField = NumberField {
    id: "samples",
    label: "Samples",
    dimension: Dimension::Unitless,
    is_count: true,
    usual: 10.0,
    limits: [2.0, 1000.0],
};
/// The number of the needles of a curvature comb.
pub(super) const COMB_SAMPLES: NumberField = NumberField {
    id: "combSamples",
    usual: 20.0,
    ..SAMPLES
};
pub(super) const PER_SPAN: NumberField = NumberField {
    id: "perSpan",
    label: "Number Per Span",
    dimension: Dimension::Unitless,
    is_count: true,
    usual: 20.0,
    limits: [1.0, 200.0],
};
pub(super) const STEP: NumberField = NumberField {
    id: "arcLength",
    label: "Spacing",
    dimension: Dimension::Length,
    is_count: false,
    usual: 0.5,
    limits: [0.001, 100.0], // tol:input-range — 0.01 mm to 1 m
};
/// The largest length between two angles along an edge.
pub(super) const ANGLE_STEP: NumberField = NumberField {
    id: "angleArcLength",
    label: "Spacing",
    dimension: Dimension::Length,
    is_count: false,
    usual: 0.1,
    limits: [0.000_1, 100.0], // tol:input-range — 0.001 mm to 1 m
};
/// The size of a comb when the user does not want the automatic one.
pub(super) const COMB_SCALE: NumberField = NumberField {
    id: "combScale",
    label: "Comb Scale",
    dimension: Dimension::Unitless,
    is_count: false,
    usual: 1.0,
    limits: [0.001, 1000.0], // tol:input-range — a scale without a unit
};
/// The smallest radius that a comb shows.
pub(super) const RADIUS_MIN: NumberField = NumberField {
    id: "radiusMinimum",
    label: "Min. Radius Limit",
    dimension: Dimension::Length,
    is_count: false,
    usual: 0.1,
    limits: [0.000_1, 10_000.0], // tol:input-range — 0.001 mm to 100 m
};
/// The largest radius that a comb shows.
pub(super) const RADIUS_MAX: NumberField = NumberField {
    id: "radiusMaximum",
    label: "Max. Radius Limit",
    usual: 100.0,
    ..RADIUS_MIN
};
/// The length of the longest needle of a comb.
pub(super) const CUTOFF: NumberField = NumberField {
    id: "combCutoff",
    label: "Cutoff Value",
    usual: 1.0,
    ..RADIUS_MIN
};
/// The usual tolerances are the ones of the class-A tools: 0.01 mm, 0.1 degrees, and 10 %.
pub(super) const GAP_LIMIT: NumberField = NumberField {
    id: "gapTolerance",
    label: "Gap Tolerance",
    dimension: Dimension::Length,
    is_count: false,
    usual: 0.001, // tol:class-a-g0 — 0.01 mm
    limits: [0.0, 1.0],
};
pub(super) const ANGLE_LIMIT: NumberField = NumberField {
    id: "angleTolerance",
    label: "Angle Tolerance",
    dimension: Dimension::Angle,
    is_count: false,
    usual: std::f64::consts::PI / 1800.0, // tol:class-a-g1 — 0.1 degrees
    limits: [0.0, std::f64::consts::PI],
};
pub(super) const RATIO_LIMIT: NumberField = NumberField {
    id: "curvatureTolerance",
    label: "Curvature Tolerance",
    dimension: Dimension::Unitless,
    is_count: false,
    usual: 0.1, // tol:class-a-g2 — part of the larger curvature
    limits: [0.0, 1.0],
};

/// How much larger than the differences the bars at a joint are.
pub(super) const TANGENCY_SCALE: NumberField = NumberField {
    id: "tangencyScale",
    label: "Tangency Scale",
    dimension: Dimension::Unitless,
    is_count: false,
    usual: 10.0,
    limits: [0.1, 100.0],
};
pub(super) const CURVATURE_SCALE: NumberField = NumberField {
    id: "curvatureScale",
    label: "Curvature Scale",
    dimension: Dimension::Unitless,
    is_count: false,
    usual: 5.0,
    limits: [0.1, 100.0],
};

/// How much longer than the deviations their needles are.
pub(super) const DEVIATION_SCALE: NumberField = NumberField {
    id: "deviationScale",
    label: "Scale",
    dimension: Dimension::Unitless,
    is_count: false,
    usual: 1.0,
    limits: [0.01, 100.0],
};
/// A needle of a comb outside these two limits is grey. Zero shows all needles from the smallest one.
pub(super) const LEAST_SHOWN: NumberField = NumberField {
    id: "minThreshold",
    label: "Min Display Threshold",
    dimension: Dimension::Length,
    is_count: false,
    usual: 0.0,
    limits: [0.0, 1.0e5], // tol:input-range — 0 to 1 km
};
/// Without a value there is no limit.
pub(super) const MOST_SHOWN: NumberField = NumberField {
    id: "maxThreshold",
    label: "Max Display Threshold",
    usual: f64::INFINITY,
    ..LEAST_SHOWN
};

/// A distance below this one is acceptable in a map of deviations.
pub(super) const ACCEPTABLE: NumberField = NumberField {
    id: "acceptableDistance",
    label: "Acceptable Distance",
    dimension: Dimension::Length,
    is_count: false,
    usual: 0.1,
    limits: [0.000_1, 1000.0], // tol:input-range — 0.001 mm to 10 m
};
/// The distance at the end of the colors of a map.
pub(super) const RAMP: NumberField = NumberField {
    id: "rampDistance",
    label: "Ramp Distance",
    usual: 1.0,
    ..ACCEPTABLE
};
/// The radius of the sphere that touches the surfaces.
pub(super) const SPHERE_RADIUS: NumberField = NumberField {
    id: "sphereRadius",
    label: "Sphere Radius",
    usual: 10.0,
    ..ACCEPTABLE
};
/// The smallest radius that a surface can have where the sphere touches it.
pub(super) const CONTACT_RADIUS: NumberField = NumberField {
    id: "smallestRadius",
    label: "Radius",
    usual: 0.1,
    ..ACCEPTABLE
};
/// The largest turn of the normal between two places of an analysis.
pub(super) const TRIANGLE_ANGLE: NumberField = NumberField {
    id: "triangleAngle",
    label: "Triangulation Angle Tolerance",
    dimension: Dimension::Angle,
    is_count: false,
    usual: std::f64::consts::PI / 900.0, // tol:input-range — 0.2 degrees
    limits: [std::f64::consts::PI / 3600.0, std::f64::consts::PI / 36.0], // tol:input-range — 0.05 to 5 degrees
};

/// The curves of constant U on each span of a surface.
pub(super) const ISOPARMS_U: NumberField = NumberField {
    id: "isoparmsU",
    label: "Isoparms U",
    usual: 1.0,
    limits: [1.0, 64.0],
    ..SAMPLES
};
pub(super) const ISOPARMS_V: NumberField = NumberField {
    id: "isoparmsV",
    label: "Isoparms V",
    ..ISOPARMS_U
};

/// The curvature of the curves on a surface in 1/mm, or in 1/mm² for the Gaussian one.
pub(super) const CURVATURE_VALUE: NumberField = NumberField {
    id: "curvatureValue",
    label: "Curvature Value",
    dimension: Dimension::Unitless,
    is_count: false,
    usual: 0.0,
    limits: [-1.0e6, 1.0e6], // tol:input-range — the limits of a Gaussian curvature
};
/// How many times the search for these curves halves each side of a surface.
pub(super) const SUBDIVISIONS: NumberField = NumberField {
    id: "subdivisions",
    label: "Subdivisions",
    usual: 4.0,
    limits: [1.0, 6.0],
    ..SAMPLES
};

/// A coordinate of the place from where an eye sees a horizon.
const fn eye(id: &'static str, label: &'static str) -> NumberField {
    NumberField {
        id,
        label,
        dimension: Dimension::Length,
        is_count: false,
        usual: 0.0,
        limits: [-1.0e5, 1.0e5], // tol:input-range — 1 km
    }
}
pub(super) const EYE: [&NumberField; 3] = [
    &eye("viewPointX", "View Point X"),
    &eye("viewPointY", "View Point Y"),
    &eye("viewPointZ", "View Point Z"),
];

/// A part of the direction of a parallel view. The usual one is down.
const fn direction(id: &'static str, label: &'static str, usual: f64) -> NumberField {
    NumberField {
        usual,
        dimension: Dimension::Unitless,
        ..eye(id, label)
    }
}
pub(super) const DIRECTION: [&NumberField; 3] = [
    &direction("viewDirectionX", "View Direction X", 0.0),
    &direction("viewDirectionY", "View Direction Y", 0.0),
    &direction("viewDirectionZ", "View Direction Z", -1.0),
];

/// The limits of Check Model.
pub(super) const SHORT_EDGE: NumberField = NumberField {
    id: "shortEdgeLength",
    label: "Short Edges",
    usual: 0.01, // tol:transfer — 0.1 mm
    ..RADIUS_MIN
};
pub(super) const INDISTINCT_KNOTS: NumberField = NumberField {
    id: "indistinctKnotDistance",
    label: "Indistinct Knots",
    dimension: Dimension::Unitless,
    is_count: false,
    usual: 1.0e-6,          // tol:parameter — the usual distance of the class-A tools
    limits: [1.0e-12, 1.0], // tol:input-range — a distance of parameters
};
pub(super) const MOST_DEGREE: NumberField = NumberField {
    id: "mostDegree",
    label: "Maximum Degree",
    dimension: Dimension::Unitless,
    is_count: true,
    usual: 7.0,
    limits: [1.0, 25.0],
};
pub(super) const MOST_SPANS: NumberField = NumberField {
    id: "mostSpans",
    label: "Maximum spans allowed",
    usual: 200.0,
    limits: [1.0, 10_000.0],
    ..MOST_DEGREE
};
pub(super) const CHECK_ANGLE: NumberField = NumberField {
    id: "checkAngle",
    label: "Tangent Angle G1",
    ..ANGLE_LIMIT
};

const FIELDS: [&NumberField; 38] = [
    &SHORT_EDGE,
    &INDISTINCT_KNOTS,
    &MOST_DEGREE,
    &MOST_SPANS,
    &CHECK_ANGLE,
    &CURVATURE_VALUE,
    &SUBDIVISIONS,
    EYE[0],
    EYE[1],
    EYE[2],
    DIRECTION[0],
    DIRECTION[1],
    DIRECTION[2],
    &ISOPARMS_U,
    &ISOPARMS_V,
    &ACCEPTABLE,
    &RAMP,
    &SPHERE_RADIUS,
    &CONTACT_RADIUS,
    &TRIANGLE_ANGLE,
    &DEVIATION_SCALE,
    &LEAST_SHOWN,
    &MOST_SHOWN,
    &RADIUS,
    &SAMPLES,
    &PER_SPAN,
    &STEP,
    &GAP_LIMIT,
    &ANGLE_LIMIT,
    &RATIO_LIMIT,
    &TANGENCY_SCALE,
    &CURVATURE_SCALE,
    &ANGLE_STEP,
    &COMB_SCALE,
    &COMB_SAMPLES,
    &RADIUS_MIN,
    &RADIUS_MAX,
    &CUTOFF,
];

/// The field with this identity in a panel; `None` for a field that has no number.
pub(super) fn number_field(id: &str) -> Option<&'static NumberField> {
    let found = FIELDS.into_iter().find(|field| field.id == id);
    found.or_else(|| table_field(id))
}

impl NumberField {
    pub(super) fn of(&self, options: &LocatorOptions) -> f64 {
        options.numbers.get(self.id).copied().unwrap_or(self.usual)
    }

    pub(super) fn control(
        &self,
        options: &LocatorOptions,
        units: &UnitsOfMeasure,
    ) -> PanelControlSpec {
        PanelControlSpec::QuantityInput {
            id: self.id.into(),
            label: self.label.into(),
            dimension: self.dimension,
            expression: self.shown(self.of(options), units),
            parameter_menu: false,
        }
    }

    /// The track of a slider between two values, in the unit that the field shows.
    pub(super) fn track(&self, ends: [f64; 2], units: &UnitsOfMeasure) -> [f64; 2] {
        ends.map(|end| {
            let text = self.shown(end, units);
            let number = text
                .split(' ')
                .next()
                .and_then(|number| number.parse().ok());
            number.unwrap_or(end)
        })
    }

    /// The row of the browser, such as "Check Radius: 10 mm".
    pub(super) fn row(&self, options: &LocatorOptions, units: &UnitsOfMeasure) -> String {
        format!("{}: {}", self.label, self.shown(self.of(options), units))
    }

    fn shown(&self, value: f64, units: &UnitsOfMeasure) -> String {
        match self.dimension {
            _ if value.is_infinite() => "infinity".into(),
            Dimension::Unitless => value.to_string(),
            dimension => amount_text(value, dimension, units),
        }
    }

    /// A number without a unit is in the unit of the document. A count is a whole number.
    pub(super) fn read(
        &self,
        typed: &PanelValue,
        units: &UnitsOfMeasure,
    ) -> Result<f64, DomainError> {
        let read = |text: &str| units.parse(text, self.dimension).ok().map(|it| it.value);
        let value = match typed {
            PanelValue::Expression(text) | PanelValue::Text(text) => read(text),
            PanelValue::Quantity(typed) => Some(typed.value),
            _ => None,
        };
        let [low, high] = self.limits;
        let is_whole = |it: &f64| !self.is_count || it.fract() == 0.0;
        let value = value.filter(|it| (low..=high).contains(it) && is_whole(it));
        value.ok_or_else(|| {
            let limits = self.limits.map(|limit| self.shown(limit, units));
            let subject = format!("{} with {typed:?}", self.label);
            refused(subject, &format!("{} to {}", limits[0], limits[1]))
        })
    }
}
