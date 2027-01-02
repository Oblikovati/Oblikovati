// SPDX-License-Identifier: GPL-2.0-only
//! Read and show the operations of Edit Curve that cut a curve (#4405).
use super::super::{panel_parts::number, source_args::SourceArgs};
use crate::{
    features::spec::prelude::*,
    surfacing::curve_tools::reshape::{CurveDivision, CutOutput, CutPlaces},
};
use serde_json::Value;

/// Panel text and API name of a section mode.
pub(super) const MODES: [(&str, &str); 2] = [("Segment", "segment"), ("Slice", "slice")];
/// Panel text and API name of what a slice makes.
pub(super) const SLICES: [(&str, &str); 2] = [
    ("Create Curve", "curve"),
    ("Insert Edit Points", "editPoints"),
];
/// Panel text and API name of a rule for the cuts.
pub(super) const CRITERIA: [(&str, &str); 3] = [
    ("Geometry", "geometry"),
    ("Parameter", "parameter"),
    ("Distance", "distance"),
];
/// The arguments of each rule, in the order of [`CRITERIA`].
const OWN: [&[&str]; 3] = [
    &["cutters", "plane"],
    &["parameters", "count"],
    &["distance", "repeat"],
];

/// The cuts of the operation `name`.
pub(super) fn division(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    name: &str,
) -> Result<CurveDivision, DomainError> {
    let places = match name {
        "breakAtInflections" => CutPlaces::Inflections {},
        "breakAtCrossings" => CutPlaces::Crossings { with_itself: true },
        _ => return section(doc, source),
    };
    Ok(CurveDivision {
        places,
        output: CutOutput::Pieces,
    })
}

fn section(doc: &PartDocument, source: SourceArgs<'_>) -> Result<CurveDivision, DomainError> {
    let rule = source.choice_or_first("criterion", &CRITERIA)?;
    refuse_other_rules(source, rule)?;
    Ok(CurveDivision {
        places: match rule {
            "geometry" => crossed_places(source)?,
            "parameter" => parameter_places(source)?,
            _ => CutPlaces::Distance {
                distance: source.length(doc, "distance")?,
                repeat: source.count("repeat", 1)?,
            },
        },
        output: output(source)?,
    })
}

fn is_given(source: SourceArgs<'_>, key: &str) -> bool {
    let value = source.args.get(key).unwrap_or(&Value::Null);
    !value.is_null() && value.as_array().is_none_or(|items| !items.is_empty())
}

/// An argument of a rule that the request does not select would have no effect.
fn refuse_other_rules(source: SourceArgs<'_>, rule: &str) -> Result<(), DomainError> {
    let others = CRITERIA
        .iter()
        .zip(OWN)
        .filter(|((_, name), _)| *name != rule);
    let mut keys = others.flat_map(|(_, keys)| keys);
    match keys.find(|key| is_given(source, key)) {
        Some(key) => Err(wire_err(
            source.label(key),
            format!("no value with the criterion {rule:?}"),
        )),
        None => Ok(()),
    }
}

/// One of the cutting curves and the plane: both together do not tell which one cuts.
fn crossed_places(source: SourceArgs<'_>) -> Result<CutPlaces, DomainError> {
    match (is_given(source, "cutters"), source.text("plane")) {
        (true, None) => Ok(CutPlaces::Crossings { with_itself: false }),
        (false, Some(_)) => Ok(CutPlaces::Plane {}),
        _ => Err(wire_err(
            source.label("criterion"),
            "cutters or a plane for the criterion \"geometry\"",
        )),
    }
}

fn parameter_places(source: SourceArgs<'_>) -> Result<CutPlaces, DomainError> {
    let parts = source.count("count", 0)?;
    match (is_given(source, "parameters"), parts) {
        (true, 0) => Ok(CutPlaces::Fractions {
            fractions: source.typed("parameters", "a list of numbers from 0 to 1")?,
        }),
        // The contract counts the parts, and the recipe counts the cuts between them.
        (false, 2..) => Ok(CutPlaces::Even { count: parts - 1 }),
        _ => Err(wire_err(
            format!("{} {parts}", source.label("count")),
            "parameters, or a count of 2 or more equal parts",
        )),
    }
}

fn output(source: SourceArgs<'_>) -> Result<CutOutput, DomainError> {
    let made = source.text("sliceOutput");
    if source.choice_or_first("sectionMode", &MODES)? == MODES[0].1 {
        return match made {
            None => Ok(CutOutput::Pieces),
            Some(made) => Err(wire_err(
                format!("{} {made:?}", source.label("sliceOutput")),
                "no value with the section mode \"segment\"",
            )),
        };
    }
    let is_curve = source.choice_or_first("sliceOutput", &SLICES)? == SLICES[0].1;
    Ok(match is_curve {
        true => CutOutput::Curve,
        false => CutOutput::EditPoints,
    })
}

/// The values of the cuts in the panel.
pub(super) fn shown_division(division: &CurveDivision) -> InitialPanelValues {
    let (mode, slice) = match division.output {
        CutOutput::Pieces => (MODES[0].0, SLICES[0].0),
        CutOutput::Curve => (MODES[1].0, SLICES[0].0),
        CutOutput::EditPoints => (MODES[1].0, SLICES[1].0),
    };
    let mut shown = panel_map([
        ("sectionMode", choice_value(mode)),
        ("sliceOutput", choice_value(slice)),
    ]);
    shown.extend(shown_places(&division.places));
    shown
}

fn shown_places(places: &CutPlaces) -> InitialPanelValues {
    let rule = |place: usize| ("criterion", choice_value(CRITERIA[place].0));
    match places {
        CutPlaces::Fractions { fractions } => {
            let texts = fractions.iter().map(f64::to_string).collect::<Vec<_>>();
            let list = PanelValue::Text(texts.join(", "));
            panel_map([rule(1), ("parameters", list)])
        }
        CutPlaces::Even { count } => panel_map([rule(1), ("count", number(*count as f64))]),
        CutPlaces::Distance { distance, repeat } => panel_map([
            rule(2),
            ("distance", expr_val(*distance, "cm")),
            ("repeat", number(*repeat as f64)),
        ]),
        _ => panel_map([rule(0)]),
    }
}

#[cfg(test)]
#[path = "division_args_tests.rs"]
mod tests;
