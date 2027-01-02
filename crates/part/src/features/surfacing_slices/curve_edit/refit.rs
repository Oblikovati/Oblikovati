// SPDX-License-Identifier: GPL-2.0-only
//! The rebuild types of Rebuild Curve: fields, arguments, and the values of an edit (#4405).
use super::super::{
    curve_input::shown_curve,
    panel_parts::{choice, number, quantity, toggle},
    source_args::SourceArgs,
};
use crate::{
    feature::surfacing_feature::CurveEditRecipe,
    features::{field::picks, panel_input::PanelInput, spec::prelude::*},
    surfacing::align_rebuild::{CurveRefit, RebuildType, SpanLimit},
    tolerances::PLANARITY_SEW_TOL,
};
use serde_json::{Value, json};

pub(super) const TYPE: &str = "rebuildType";
pub(super) const REFERENCE: &str = "second";
const MATCH: &str = "Match Knots";
const TYPES: [(&str, &str); 5] = [
    ("Reduce Spans", "reduceSpans"),
    ("Curvature", "curvature"),
    ("Del Multi Knots", "delMultiKnots"),
    ("Uniform Knots", "uniformKnots"),
    (MATCH, "matchKnots"),
];
pub(super) const TYPE_NAMES: &[&str] =
    &[TYPES[0].1, TYPES[1].1, TYPES[2].1, TYPES[3].1, TYPES[4].1];
const TYPE_LABELS: &[&str] = &[TYPES[0].0, TYPES[1].0, TYPES[2].0, TYPES[3].0, TYPES[4].0];
const LIMITS: &[&str] = &["Absolute", "Relative"];
const SAME_ARGS: [&str; 5] = ["curve", "operation", "keepOriginals", TYPE, "smooth"];

pub(super) const TYPE_FIELD: FieldBlueprint = choice(TYPE, "Rebuild Type", TYPE_LABELS, TYPES[0].0);
pub(super) const REFERENCE_FIELD: FieldBlueprint = picks(
    REFERENCE,
    "Reference Curve",
    SelectorKind::Curve,
    0,
    Some(1),
);
pub(super) const TOLERANCE_FIELD: FieldBlueprint =
    quantity("tolerance", "Tolerance", Dimension::Length, "1 mm");
pub(super) const CHANGE_DEGREE: FieldBlueprint = toggle("changeDegree", "Change Degree", false);
pub(super) const LIMIT_FIELDS: [FieldBlueprint; 3] = [
    choice("maxSpansType", "Max Spans Type", LIMITS, LIMITS[0]),
    quantity("maxSpans", "Max Spans", Dimension::Unitless, "10"),
    quantity(
        "maxSpansFactor",
        "Max Spans Factor",
        Dimension::Unitless,
        "2",
    ),
];
pub(super) const CV_FIELDS: [FieldBlueprint; 2] = [
    toggle("changeCvs", "Change Number of CVs", false),
    quantity("cvs", "Number of CVs", Dimension::Unitless, "7"),
];
pub(super) const SMOOTHING: FieldBlueprint = toggle("smooth", "Smoothing", false);

/// The fields that only a rebuild type reads.
const OWN: [&str; 10] = [
    TYPE,
    REFERENCE,
    "tolerance",
    "changeDegree",
    "degree",
    "maxSpansType",
    "maxSpans",
    "maxSpansFactor",
    "changeCvs",
    "cvs",
];

fn chosen<'a>(values: &'a InitialPanelValues, field: &str, first: &'a str) -> &'a str {
    match values.get(field) {
        Some(PanelValue::Choice(label)) => label,
        _ => first,
    }
}

fn is_on(values: &InitialPanelValues, field: &str) -> bool {
    values.get(field) == Some(&PanelValue::Toggle(true))
}

/// Each type shows the settings that it reads.
pub(super) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let method = chosen(values, TYPE, TYPES[0].0);
    let is_relative = chosen(values, "maxSpansType", LIMITS[0]) == LIMITS[1];
    let (bends, even) = (method == TYPES[1].0, method == TYPES[3].0);
    match field {
        "spans" => false,
        "tolerance" => !even && method != MATCH,
        "degree" => bends || (even && is_on(values, "changeDegree")),
        "maxSpansType" => bends,
        "maxSpans" => bends && !is_relative,
        "maxSpansFactor" => bends && is_relative,
        "changeDegree" | "changeCvs" => even,
        "cvs" => even && is_on(values, "changeCvs"),
        REFERENCE => method == MATCH,
        _ => true,
    }
}

/// The reference curve comes before the curve to rebuild.
pub(super) fn prompt(values: &InitialPanelValues) -> Option<&'static str> {
    let has_reference =
        matches!(values.get(REFERENCE), Some(PanelValue::Selection(items)) if !items.is_empty());
    let is_waiting = chosen(values, TYPE, TYPES[0].0) == MATCH && !has_reference;
    is_waiting.then_some("Select curve to match")
}

/// A fit reads none of the fields of a type.
pub(super) fn not_used(input: &mut PanelInput<'_>) {
    input.not_applicable(&OWN.map(|field| if field == "degree" { TYPE } else { field }));
    input.not_applicable(&["smooth"]);
}

pub(super) fn is_own(field: &str) -> bool {
    field == "smooth" || (OWN.contains(&field) && field != "degree")
}

/// The fields that the chosen type does not show.
fn not_read(input: &mut PanelInput<'_>) {
    let values = input.values().clone();
    let hidden = OWN.into_iter().filter(|field| !is_shown(field, &values));
    input.not_applicable(&hidden.collect::<Vec<_>>());
}

/// Add the arguments of the chosen type to `args`.
pub(super) fn read(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    let values = input.values().clone();
    not_read(input);
    input.not_applicable(&["spans", "changeDegree", "changeCvs", "maxSpansType"]);
    args[TYPE] = json!(input.choice_as(TYPE, &TYPES)?);
    args["smooth"] = json!(input.toggle("smooth")?);
    if is_shown(REFERENCE, &values) {
        input.single_pick(REFERENCE)?;
        args[REFERENCE] = input.curves(REFERENCE)?.remove(0);
    }
    read_sizes(input, &values, args)
}

fn read_sizes(
    input: &mut PanelInput<'_>,
    values: &InitialPanelValues,
    args: &mut Value,
) -> Result<(), DomainError> {
    for field in ["degree", "maxSpans", "cvs"] {
        if is_shown(field, values) {
            args[field] = json!(input.count(field)?);
        }
    }
    if is_shown("maxSpansFactor", values) {
        args["maxSpansFactor"] = json!(input.number("maxSpansFactor")?);
    }
    if is_shown("tolerance", values) {
        args["tolerance"] = json!(input.expression("tolerance")?);
    }
    Ok(())
}

/// The recipe of a request that names its type.
pub(super) fn recipe(
    doc: &PartDocument,
    source: SourceArgs<'_>,
) -> Result<CurveEditRecipe, DomainError> {
    let name = source.choice(TYPE, &TYPES)?;
    let (method, own) = method(source, name)?;
    source.only(&[&SAME_ARGS, own].concat())?;
    let tolerance = match source.text("tolerance") {
        Some(_) => source.length(doc, "tolerance")?,
        None => 0.1,
    };
    let refit = CurveRefit {
        method,
        tolerance: in_range(source, "tolerance", tolerance, [PLANARITY_SEW_TOL, 100.0])?,
        smoothing: source.switch("smooth", false)?,
    };
    Ok(CurveEditRecipe::Refit { refit })
}

type Method = (RebuildType, &'static [&'static str]);

/// The type, and the arguments that only it reads.
fn method(source: SourceArgs<'_>, name: &str) -> Result<Method, DomainError> {
    let degree = || given_count(source, "degree", [1, 9]);
    Ok(match name {
        "curvature" => {
            let (degree, limit) = (degree()?.unwrap_or(3), limit(source)?);
            let own = &["degree", "maxSpans", "maxSpansFactor", "tolerance"];
            (RebuildType::Curvature { degree, limit }, own)
        }
        "delMultiKnots" => (RebuildType::DelMultiKnots {}, &["tolerance"]),
        "uniformKnots" => {
            let (degree, cvs) = (degree()?, given_count(source, "cvs", [2, 200])?);
            (
                RebuildType::UniformKnots { degree, cvs },
                &["degree", "cvs"],
            )
        }
        "matchKnots" => (RebuildType::MatchKnots {}, &[REFERENCE]),
        _ => (RebuildType::ReduceSpans {}, &["tolerance"]),
    })
}

fn limit(source: SourceArgs<'_>) -> Result<SpanLimit, DomainError> {
    if source.args.get("maxSpansFactor").is_some() {
        let factor = source.number("maxSpansFactor", 2.0)?;
        let factor = in_range(source, "maxSpansFactor", factor, [0.1, 10.0])?;
        return Ok(SpanLimit::Relative(factor));
    }
    let count = given_count(source, "maxSpans", [1, 64])?;
    Ok(SpanLimit::Absolute(count.unwrap_or(10)))
}

fn given_count(
    source: SourceArgs<'_>,
    key: &str,
    [least, most]: [usize; 2],
) -> Result<Option<usize>, DomainError> {
    if source.args.get(key).is_none() {
        return Ok(None);
    }
    let count = source.count(key, least)?;
    if (least..=most).contains(&count) {
        return Ok(Some(count));
    }
    let label = format!("{} {count}", source.label(key));
    Err(wire_err(label, format!("{least} to {most}")))
}

fn in_range(
    source: SourceArgs<'_>,
    key: &str,
    value: f64,
    [least, most]: [f64; 2],
) -> Result<f64, DomainError> {
    if (least..=most).contains(&value) {
        return Ok(value);
    }
    let label = format!("{} {value}", source.label(key));
    Err(wire_err(label, format!("{least} to {most}")))
}

/// The values of a rebuilt curve in the panel.
pub(super) fn show(refit: &CurveRefit, def: &PartFeatureDefinition) -> InitialPanelValues {
    let (name, own) = shown_method(refit.method);
    let label = TYPES.iter().find(|(_, own)| *own == name);
    let mut shown = panel_map([
        (TYPE, choice_value(label.map_or("", |(label, _)| label))),
        ("smooth", PanelValue::Toggle(refit.smoothing)),
        ("tolerance", expr_val(refit.tolerance, "cm")),
        (REFERENCE, shown_curve(def, 1)),
    ]);
    shown.extend(own);
    shown
}

fn shown_method(method: RebuildType) -> (&'static str, InitialPanelValues) {
    let none = InitialPanelValues::new;
    match method {
        RebuildType::ReduceSpans {} => (TYPES[0].1, none()),
        RebuildType::Curvature { degree, limit } => (TYPES[1].1, shown_bends(degree, limit)),
        RebuildType::DelMultiKnots {} => (TYPES[2].1, none()),
        RebuildType::UniformKnots { degree, cvs } => (TYPES[3].1, shown_even(degree, cvs)),
        RebuildType::MatchKnots {} => (TYPES[4].1, none()),
    }
}

fn shown_bends(degree: usize, limit: SpanLimit) -> InitialPanelValues {
    let (kind, field, most) = match limit {
        SpanLimit::Absolute(most) => (LIMITS[0], "maxSpans", most as f64),
        SpanLimit::Relative(factor) => (LIMITS[1], "maxSpansFactor", factor),
    };
    panel_map([
        ("degree", number(degree as f64)),
        ("maxSpansType", choice_value(kind)),
        (field, number(most)),
    ])
}

fn shown_even(degree: Option<usize>, cvs: Option<usize>) -> InitialPanelValues {
    let mut shown = panel_map([
        ("changeDegree", PanelValue::Toggle(degree.is_some())),
        ("changeCvs", PanelValue::Toggle(cvs.is_some())),
    ]);
    for (field, size) in [("degree", degree), ("cvs", cvs)] {
        shown.extend(size.map(|size| (field.to_owned(), number(size as f64))));
    }
    shown
}

#[cfg(test)]
#[path = "refit_tests.rs"]
mod tests;
