// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Chamfer panel.
use crate::features::{
    panel_input::{PanelInput, PanelRequest},
    panel_values::value_text,
    spec::{InitialPanelValues, expr_val},
};
use oblikovati_api::wire::featureargs;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{Dimension, DomainError};
use oblikovati_parameters::ParameterSheet;
use serde_json::json;

const MODES: &[(&str, &str)] = &[
    ("EqualDistance", "distance"),
    ("TwoDistances", "twoDistances"),
    ("DistanceAndAngle", "distanceAndAngle"),
];

/// The fields that only some chamfers read.
const OPTIONAL_FIELDS: &[&str] = &[
    "reference_face",
    "distance2",
    "angle",
    "partial_start",
    "partial_length",
    "partial_end",
    "partial_driven",
    super::EDGE_LENGTH,
    // The selection mode has an effect on the clicks only; the edges are its result.
    "select",
];

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mode = input.choice_as("mode", MODES)?;
    let mut args = json!({
        "edgeRefs": input.edges("edges")?,
        "distance": input.expression("distance")?,
        "chamferType": mode,
        "tangentPropagation": input.toggle("chain")?,
        "edgeChainSecond": input.choice("edge_chain")? == "Single",
        "setbackSecond": input.choice("setback")? == "No Setback",
    });
    fill_chamfer_mode_args(mode, input, &mut args)?;
    fill_partial_args(input, &mut args)?;
    input.not_applicable(OPTIONAL_FIELDS);
    Ok(PanelRequest::feature(featureargs::KIND_CHAMFER, args))
}

fn fill_partial_args(
    input: &mut PanelInput<'_>,
    args: &mut serde_json::Value,
) -> Result<(), DomainError> {
    if input.toggle("partial")? {
        let edges = input.edges("edges")?;
        let [start, length, driven] = partial_span(input, &edges)?;
        args["partialStart"] = json!(start);
        args["partialLength"] = json!(length);
        args["partialDriven"] = json!(driven);
    }
    Ok(())
}

fn fill_chamfer_mode_args(
    mode: &str,
    input: &mut PanelInput<'_>,
    args: &mut serde_json::Value,
) -> Result<(), DomainError> {
    if mode != "distance"
        && let Some(face) = input.optional_pick("reference_face")?
    {
        args["referenceFace"] = json!(input.face_key("reference_face", &face)?);
    }
    match mode {
        "twoDistances" => args["distance2"] = json!(input.expression("distance2")?),
        "distanceAndAngle" => args["angle"] = json!(input.expression("angle")?),
        _ => {}
    }
    Ok(())
}

/// The start, length, and driven-dimension wire token of a partial chamfer.
fn partial_span(input: &mut PanelInput<'_>, edges: &[String]) -> Result<[String; 3], DomainError> {
    let driven = input.choice("partial_driven")?;
    if driven == "To End" {
        let start = input.expression("partial_start")?;
        return Ok([start, input.expression("partial_length")?, "toEnd".into()]);
    }
    let (edge, end) = (sole_edge_cm(input, edges)?, input.length_cm("partial_end")?);
    let (start, length, token) = driven_span_from_end(input, &driven, edge, end)?;
    Ok([centimeters(start), centimeters(length), token.into()])
}

fn driven_span_from_end(
    input: &mut PanelInput<'_>,
    driven: &str,
    edge: f64,
    end: f64,
) -> Result<(f64, f64, &'static str), DomainError> {
    if driven == "Chamfer" {
        let start = input.length_cm("partial_start")?;
        return Ok((start, edge - start - end, "chamfer"));
    }
    let length = input.length_cm("partial_length")?;
    Ok((edge - length - end, length, "toStart"))
}

fn centimeters(value: f64) -> String {
    value_text(&expr_val(value, "cm"))
}

fn sole_edge_cm(input: &PanelInput<'_>, edges: &[String]) -> Result<f64, DomainError> {
    let [edge] = edges else {
        return Err(input.refuse("partial", "one edge for a partial chamfer"));
    };
    input.part.edge_length(edge)
}

/// The text of the dimension that follows from the other two, for the panel.
pub(crate) fn driven_note(
    values: &InitialPanelValues,
    parameters: &ParameterSheet,
) -> Option<String> {
    let length = |id, default| shown_length(values, parameters, id, default);
    let edge = length(super::EDGE_LENGTH, "0 mm").filter(|edge| *edge > 0.0)?;
    let start = length("partial_start", "0 mm")?;
    let chamfer = length("partial_length", "10 mm")?;
    let end = length("partial_end", "0 mm")?;
    let (label, rest) = driven_span(values, edge, start, chamfer, end);
    let millimeters = value_text(&expr_val(rest * 10.0, "mm"));
    Some(format!("{label} {millimeters}"))
}

fn driven_span(
    values: &InitialPanelValues,
    edge: f64,
    start: f64,
    chamfer: f64,
    end: f64,
) -> (&'static str, f64) {
    let driven = match values.get("partial_driven") {
        Some(PanelValue::Choice(driven)) => driven.as_str(),
        _ => "To End",
    };
    match driven {
        "To Start" => ("Distance to Start", edge - chamfer - end),
        "Chamfer" => ("Partial Length", edge - start - end),
        _ => ("Distance to End", edge - start - chamfer),
    }
}

/// The value of a length field in cm, or of `default` when the panel does not have the field.
fn shown_length(
    values: &InitialPanelValues,
    parameters: &ParameterSheet,
    id: &str,
    default: &str,
) -> Option<f64> {
    let text = values
        .get(id)
        .map_or_else(|| default.to_owned(), value_text);
    let quantity = parameters.evaluate_expression(&text).ok()?;
    if quantity.dimension == Dimension::Length {
        return Some(quantity.value);
    }
    // A number without a unit is in the length unit of the document, as in the request.
    let quantity = parameters.evaluate_expression(&format!("{text} mm")).ok()?;
    Some(quantity.value)
}

/// Exchange the two distances of the panel.
pub(super) fn swap_distances(values: &mut InitialPanelValues) {
    // Both fields show the same default until the user changes them.
    let default = || PanelValue::Expression("2 mm".into());
    let first = values.remove("distance").unwrap_or_else(default);
    let second = values.remove("distance2").unwrap_or_else(default);
    values.insert("distance".into(), second);
    values.insert("distance2".into(), first);
}
