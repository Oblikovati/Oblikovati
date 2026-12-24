// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Chamfer panel.
use crate::features::{
    panel_input::{PanelInput, PanelRequest},
    panel_values::value_text,
    spec::{InitialPanelValues, expr_val},
    wire_helpers::{dto::decode_wire_ref, wire_err},
};
use oblikovati_api::wire::featureargs;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;
use serde_json::json;

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let modes = [
        ("EqualDistance", "distance"),
        ("TwoDistances", "twoDistances"),
        ("DistanceAndAngle", "distanceAndAngle"),
    ];
    let mode = input.choice_as("mode", &modes)?;
    let mut args = json!({
        "edgeRefs": input.edges("edges")?,
        "distance": input.expression("distance")?,
        "chamferType": mode,
        "tangentPropagation": input.toggle("chain")?,
    });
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
    if input.toggle("partial")? {
        let edges: Vec<String> = input.edges("edges")?;
        let [start, length] = partial_span(input, &edges)?;
        args["partialStart"] = json!(start);
        args["partialLength"] = json!(length);
    }
    input.not_applicable(&[
        "reference_face",
        "distance2",
        "angle",
        "partial_start",
        "partial_length",
        "partial_end",
        "partial_driven",
        // The selection mode has an effect on the clicks only; the edges are its result.
        "select",
    ]);
    Ok(PanelRequest::feature(featureargs::KIND_CHAMFER, args))
}

/// The start and the length of a partial chamfer. The driven dimension is the rest of the edge.
fn partial_span(input: &mut PanelInput<'_>, edges: &[String]) -> Result<[String; 2], DomainError> {
    let driven = input.choice("partial_driven")?;
    if driven == "To End" {
        let start = input.expression("partial_start")?;
        return Ok([start, input.expression("partial_length")?]);
    }
    let edge = sole_edge_cm(input, edges)?;
    let end = input.length_cm("partial_end")?;
    if driven == "Chamfer" {
        let start = input.length_cm("partial_start")?;
        return Ok([start, edge - start - end].map(centimeters));
    }
    let length = input.length_cm("partial_length")?;
    Ok([edge - length - end, length].map(centimeters))
}

fn centimeters(value: f64) -> String {
    value_text(&expr_val(value, "cm"))
}

fn sole_edge_cm(input: &PanelInput<'_>, edges: &[String]) -> Result<f64, DomainError> {
    let [edge] = edges else {
        return Err(input.refuse("partial", "one edge for a partial chamfer"));
    };
    let key = decode_wire_ref(edge, "chamfer edge")?;
    let body = input.part.body_with(&key);
    let length = body
        .and_then(|body| body.edge_length(input.part.scope(), input.part.document_guid(), &key));
    length.map_err(|cause| wire_err("chamfer partial edge", cause))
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
