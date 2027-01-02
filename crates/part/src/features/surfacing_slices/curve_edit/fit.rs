// SPDX-License-Identifier: GPL-2.0-only
//! Fit Curve: a rebuild with one span that shows how far the new curve is from its source (#4405).
use super::super::{
    keep_source::KEEP_ORIGINALS,
    panel_parts::{choice, toggle},
};
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::FeatureId,
    features::{
        panel_input::PanelInput,
        spec::{open_section, prelude::*},
    },
    kernel::body_queries::hex_key,
};

/// The ribbon command selects the purpose, thus the panel does not show this field.
const PURPOSE: &str = "purpose";
const FIT: &str = "Fit";
const NAME: &str = "curveName";
const FIRST_NAME: &str = "fit curve";
const CURVATURE: &str = "fitCurvature";
const DEVIATION: &str = "fitDeviation";
const MODIFY: &str = "modifyTarget";
const FIT_SPANS: &str = "1";
const DOWN: [f64; 3] = [0.0, 0.0, -1.0];
const OWN: [&str; 6] = [NAME, CURVATURE, DEVIATION, MODIFY, "resetAll", "resetFit"];

pub(super) const PURPOSE_FIELD: FieldBlueprint =
    choice(PURPOSE, "Purpose", &["Rebuild", FIT], "Rebuild");

pub(super) const CONTROL: SectionBlueprint = open_section(
    "fit",
    "Fit Curve Control",
    &[
        FieldBlueprint::Text {
            id: NAME,
            label: "Curve Name",
            required: false,
        },
        toggle(CURVATURE, "Curvature", false),
        toggle(DEVIATION, "Deviation", true),
        toggle(MODIFY, "Modify target", false),
        FieldBlueprint::Button {
            id: "resetAll",
            label: "Reset",
            press: |values| {
                let is_kept = |field: &str| [PURPOSE, "curve"].contains(&field);
                values.retain(|field, _| is_kept(field));
                start(values);
            },
        },
        FieldBlueprint::Button {
            id: "resetFit",
            label: "Reset (fit)",
            press: |values| {
                values.remove("degree");
                set_one_span(values);
            },
        },
    ],
);

pub(super) fn is_fit(values: &InitialPanelValues) -> bool {
    values.get(PURPOSE) == Some(&PanelValue::Choice(FIT.into()))
}

/// Each of the two tools shows its own options below the curve, the degree, and the spans.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    match field {
        PURPOSE => false,
        KEEP_ORIGINALS | "reset" => !is_fit(values),
        // The source is not there any more, thus nothing measures the distance to it.
        DEVIATION => is_fit(values) && !is_on(values, MODIFY, false),
        _ => is_fit(values) || !OWN.contains(&field),
    }
}

/// Show a curve with a given number of spans. Its original is there, or the fit replaced it.
pub(super) fn show(values: &mut InitialPanelValues) {
    let is_kept = values.remove(KEEP_ORIGINALS) != Some(PanelValue::Toggle(false));
    values.insert(PURPOSE.into(), PanelValue::Choice(FIT.into()));
    values.insert(MODIFY.into(), PanelValue::Toggle(!is_kept));
}

/// The values that Fit Curve starts with and a rebuild does not have.
pub(crate) fn follow_edit(field: &str, values: &mut InitialPanelValues) {
    if field == PURPOSE && is_fit(values) {
        start(values);
    }
}

fn start(values: &mut InitialPanelValues) {
    values.insert(NAME.into(), PanelValue::Text(FIRST_NAME.into()));
    set_one_span(values);
}

fn set_one_span(values: &mut InitialPanelValues) {
    values.insert("spans".into(), PanelValue::Expression(FIT_SPANS.into()));
}

pub(crate) fn prompt(values: &InitialPanelValues) -> Option<&'static str> {
    is_fit(values).then_some("Select the curve to fit.")
}

/// Whether the source stays, and the name of the new curve.
pub(super) fn read_options(
    input: &mut PanelInput<'_>,
) -> Result<(bool, Option<String>), DomainError> {
    input.not_applicable(&[PURPOSE, CURVATURE, DEVIATION]);
    if !is_fit(input.values()) {
        input.not_applicable(&[NAME, MODIFY]);
        return Ok((input.toggle(KEEP_ORIGINALS)?, None));
    }
    input.not_applicable(&[KEEP_ORIGINALS]);
    let name = input.note(NAME)?.map(|name| free_name(input.doc, name));
    Ok((!input.toggle(MODIFY)?, name))
}

/// The name, or the name with "#2", "#3" when a feature has it already.
fn free_name(doc: &PartDocument, name: String) -> String {
    let features = doc.features().features();
    let is_free = |name: &String| features.iter().all(|feature| feature.name() != name);
    if is_free(&name) {
        return name;
    }
    let mut numbered = (2_u64..).map(|number| format!("{name}#{number}"));
    numbered.find(is_free).unwrap_or(name)
}

fn is_on(values: &InitialPanelValues, field: &str, default: bool) -> bool {
    match values.get(field) {
        Some(PanelValue::Toggle(on)) => *on,
        _ => default,
    }
}

/// Show the comb of the new curve, and its distance from the source, as locators that stay.
pub(crate) fn add_locators(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    made: FeatureId,
    values: &InitialPanelValues,
) -> Result<(), DomainError> {
    if !is_fit(values) {
        return Ok(());
    }
    for (command, anchors) in wanted_locators(&eval.evaluate(doc)?, made, values) {
        doc.add_locator(command, &anchors, &[], DOWN)?;
    }
    Ok(())
}

fn wanted_locators(
    part: &EvaluatedPart,
    made: FeatureId,
    values: &InitialPanelValues,
) -> Vec<(&'static str, Vec<String>)> {
    let Some(result) = edge_of_feature(part, made) else {
        return Vec::new();
    };
    let is_measured = is_shown(DEVIATION, values) && is_on(values, DEVIATION, true);
    let source = source_edge(part, values).filter(|_| is_measured);
    let deviation = source.map(|it| ("Inspect.CurveDeviation", vec![it, result.clone()]));
    let has_comb = is_on(values, CURVATURE, false);
    let comb = has_comb.then(|| ("Inspect.CurveCurvature", vec![result]));
    comb.into_iter().chain(deviation).collect()
}

/// A curve of a sketch has no edge, thus no locator can follow it.
fn source_edge(part: &EvaluatedPart, values: &InitialPanelValues) -> Option<String> {
    let Some(PanelValue::Selection(items)) = values.get("curve") else {
        return None;
    };
    let item = items.first()?;
    let owner = item
        .strip_prefix("feature:")
        .or_else(|| item.strip_prefix("body:"));
    match owner {
        Some(id) => edge_of_feature(part, FeatureId(id.parse().ok()?)),
        None => item.starts_with("edge:").then(|| item.clone()),
    }
}

fn edge_of_feature(part: &EvaluatedPart, id: FeatureId) -> Option<String> {
    let body = part.evaluation().bodies_for_feature(id).next()?;
    let keys = body.edge_reference_keys(part.scope(), part.document_guid());
    Some(format!("edge:{}", hex_key(keys.ok()?.first()?)))
}

#[cfg(test)]
#[path = "fit_tests.rs"]
mod tests;
