// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Extrude panel.
use super::{ends, output};
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::{Map, Value, json};

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let (sketch, profiles) = output::profiles(input)?;
    let mut args = Map::from_iter([
        ("sketchIndex".to_owned(), json!(sketch.index)),
        ("profileIndices".to_owned(), json!(profiles)),
    ]);
    args.extend(boolean_arguments(input)?);
    args.extend(ends::arguments(input)?);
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
