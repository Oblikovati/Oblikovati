// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Extrude panel.
use super::{end_faces, ends, output, terminator};
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::{Map, Value, json};

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mut args = output::profile_arguments(input)?;
    args.extend(boolean_arguments(input)?);
    args.extend(ends::arguments(input)?);
    args.extend(end_faces::arguments(input)?);
    terminator::require_ahead(input, &args)?;
    Ok(PanelRequest::feature(
        featureargs::KIND_EXTRUDE,
        Value::Object(args),
    ))
}

/// The operation, the bodies that it changes, and the side that a cut removes. Without a selected
/// body the operation finds the bodies that the extrusion touches.
fn boolean_arguments(input: &mut PanelInput<'_>) -> Result<Map<String, Value>, DomainError> {
    let (is_surface, operation) = input.body_output()?;
    let mut args = Map::from_iter([("operation".to_owned(), json!(operation))]);
    args.extend(is_surface.then(|| ("surface".to_owned(), json!(true))));
    if operation == "new" {
        input.not_applicable(&["solids", "flip_side"]);
        return Ok(args);
    }
    let bodies = input.body_keys("solids")?;
    args.extend((!bodies.is_empty()).then(|| ("targetBodies".to_owned(), json!(bodies))));
    if operation != "cut" {
        input.not_applicable(&["flip_side"]);
        return Ok(args);
    }
    let is_flipped = input.toggle("flip_side")?;
    args.extend(is_flipped.then(|| ("flipSideToCut".to_owned(), json!(true))));
    Ok(args)
}
