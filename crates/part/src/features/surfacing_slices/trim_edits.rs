// SPDX-License-Identifier: GPL-2.0-only
//! Edits of the region pins, the stages and the projection limit of a trim (#4405).
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{part::PartFeatureDefinition, surfacing_feature::TrimRegions},
    features::{arg_edit::edit_with_args, wire_helpers::wire_err},
};
use oblikovati_api::{json::JsonValue, wire::EditFeatureArgs};
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};

const REGION_ARGS: [&str; 3] = ["regionPins", "stages", "limitProjection"];

/// True when `args` has an argument that only the add path of a trim reads.
pub(super) fn changes_regions(args: Option<&Value>) -> bool {
    args.is_some_and(|args| REGION_ARGS.iter().any(|key| args.get(key).is_some()))
}

/// Make the trim again with the arguments of the request. Region pins replace the trim mode, thus
/// a request with pins removes the mode that the trim has.
pub(super) fn edit_regions(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let mut request = request.clone();
    if let JsonValue(Some(Value::Object(args))) = &mut request.args {
        let has_pins = |pins: &Value| pins.as_array().is_some_and(|pins| !pins.is_empty());
        if args.get("regionPins").is_some_and(has_pins) {
            args.entry("trimMode").or_insert(json!(null));
        }
    }
    edit_with_args(doc, eval, &request, &[])
}

/// Refuse a trim mode when region pins select what stays.
pub(super) fn refuse_mode_with_pins(regions: &TrimRegions) -> Result<(), DomainError> {
    match regions.pins.is_empty() {
        true => Ok(()),
        false => Err(wire_err(
            "trim.trimMode",
            "a trim without region pins; set regionPins to null to use a trim mode",
        )),
    }
}

#[cfg(test)]
#[path = "trim_edits_tests.rs"]
mod tests;
