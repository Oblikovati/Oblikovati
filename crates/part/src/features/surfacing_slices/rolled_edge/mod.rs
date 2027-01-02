// SPDX-License-Identifier: GPL-2.0-only
//! Fillet Flange, Tube Flange and Panel Gap: three tools that roll an edge with one engine (#4405).
//!
//! Each tool gives the place of its ball and the fields that only it has. The section, the flange,
//! the stations and the range are the same for all of them and are read and shown here.
#[cfg(test)]
mod argument_tests;
mod directions;
pub(crate) mod fillet_flange;
mod one_side;
pub(crate) mod panel_gap;
mod range_fields;
mod roll_args;
mod side_fields;
mod side_names;
mod stations;
pub(crate) mod tube_flange;
mod value_limits;

use super::panel_parts::operation;
use crate::{
    feature::{part::PartFeatureDefinition, surfacing_feature::SurfacingOperation},
    features::{
        arg_schema::{ArgTable, NO_ARGS},
        spec::InitialPanelValues,
    },
    surfacing::fillets_blends::{
        FilletTrimType, SurfaceFilletMode,
        edge_roll::{RollMeasure, RolledEdgeSpec},
    },
};
use oblikovati_command_core::PanelValue;
pub(crate) use side_names::size_field;
pub(crate) use value_limits::refusal;

/// Panel text and API name of each section, in the order of `MODES`.
const SECTIONS: [(&str, &str); 3] = [
    ("G1 Circular", "circular"),
    ("G1 Tangent", "g1Tangent"),
    ("G2 Curvature", "g2Curvature"),
];
const MODES: [SurfaceFilletMode; 3] = [
    SurfaceFilletMode::Circular,
    SurfaceFilletMode::G1Tangent,
    SurfaceFilletMode::G2Curvature,
];

/// Panel text and API name of what the size of a section measures, in the order of `MEASURES`.
const SPECIFIES: [(&str, &str); 3] = [
    ("Radius", "radius"),
    ("Center radius", "centerRadius"),
    ("Tangent offset", "tangentOffset"),
];
const MEASURES: [RollMeasure; 3] = [
    RollMeasure::Radius,
    RollMeasure::CenterRadius,
    RollMeasure::TangentOffset,
];

/// Panel text and API name of the end of a roll.
const ENDS: [(&str, &str); 3] = [
    ("Sweep angle", "sweepAngle"),
    ("Tangent", "tangent"),
    ("Draft angle", "draftAngle"),
];

/// Panel text and API name of the trim. A curve on the panel in place of a trim has no function yet,
/// and the request refuses its name.
const TRIMS: [(&str, &str); 2] = [("Off", "off"), ("Automatic", "auto")];

/// The arguments that divide the surfaces have only their automatic values yet.
const STRUCTURE_ARGS: ArgTable = ArgTable {
    integer: &["degreeU", "degreeV", "spansU", "spansV", "maxSpans"],
    text: &["surfaceType", "shortEdgeTolerance"],
    boolean: &["explicitControl", "bezier"],
    limited: &[
        ("degreeU", &["0"]),
        ("degreeV", &["0"]),
        ("spansU", &["0"]),
        ("spansV", &["0"]),
        ("maxSpans", &["0", "100"]),
        ("surfaceType", &["multiple"]),
        ("shortEdgeTolerance", &["0.01 mm"]),
        ("explicitControl", &["false"]),
        ("bezier", &["false"]),
    ],
    ..NO_ARGS
};

fn rolled_edge(def: &PartFeatureDefinition) -> Option<&RolledEdgeSpec> {
    match operation(def)? {
        SurfacingOperation::RolledEdge { spec } => Some(spec),
        _ => None,
    }
}

/// The place of `value` in `all`, which has the order of one of the tables above.
fn place<T: PartialEq>(all: &[T], value: &T) -> usize {
    all.iter().position(|it| it == value).unwrap_or_default()
}

/// The choice of the user, or the first one of the panel.
fn chosen<'a>(values: &'a InitialPanelValues, field: &str, first: &'a str) -> &'a str {
    match values.get(field) {
        Some(PanelValue::Choice(choice)) => choice,
        _ => first,
    }
}

fn is_on(values: &InitialPanelValues, field: &str) -> bool {
    values.get(field) == Some(&PanelValue::Toggle(true))
}

const fn trim_name(trim: FilletTrimType) -> &'static str {
    match trim {
        FilletTrimType::Automatic => TRIMS[1].0,
        _ => TRIMS[0].0,
    }
}

fn trim_of(name: &str) -> FilletTrimType {
    match name == TRIMS[1].1 {
        true => FilletTrimType::Automatic,
        false => FilletTrimType::None,
    }
}

#[cfg(test)]
mod panel_gap_tests;
#[cfg(test)]
mod plate_tests;
#[cfg(test)]
mod side_tool_tests;
