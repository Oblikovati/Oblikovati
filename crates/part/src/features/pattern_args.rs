// SPDX-License-Identifier: GPL-2.0-only
//! The arguments that the rectangular and the circular pattern have in common.
use super::{
    feature_args::{contract_args, source_features},
    wire_helpers::wire_err,
};
use crate::{document::PartDocument, feature::FeatureId};
use oblikovati_api::wire::featureargs::PatternPlacement;
use oblikovati_foundation::DomainError;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// The options that the panel has and the contract does not have yet (#4432). They have the form of
/// the stored recipe, thus no name of the contract is declared here again.
pub(crate) const HOST_OPTIONS: &str = "hostOptions";

/// Read the options of the panel; a request of the API has none.
pub(crate) fn host_options<T: DeserializeOwned + Default>(args: &Value) -> Result<T, DomainError> {
    let Some(options) = args.get(HOST_OPTIONS) else {
        return Ok(T::default());
    };
    let read = serde_json::from_value(options.clone());
    read.map_err(|cause| wire_err(format!("{HOST_OPTIONS} {options}"), cause))
}

/// Read the source features and the contract arguments of a pattern.
///
/// The contract lists sources as names; a script can also give feature numbers.
pub(crate) fn pattern_args<T: DeserializeOwned>(
    doc: &PartDocument,
    args: &Value,
    kind: &str,
) -> Result<(Vec<FeatureId>, T), DomainError> {
    let sources = source_features(doc, args)?;
    let mut others = args.clone();
    others["sourceFeatures"] = json!([]);
    if let Some(others) = others.as_object_mut() {
        others.remove(HOST_OPTIONS);
    }
    Ok((sources, contract_args(&others, kind)?))
}

/// Refuse the placement options that the pattern engine does not have.
pub(crate) fn require_supported_placement(
    placement: &PatternPlacement,
    count_expressions: &[&str],
) -> Result<(), DomainError> {
    if let Some(text) = count_expressions.iter().find(|text| !text.is_empty()) {
        let expected = "a number in count; a count expression is not available";
        return Err(wire_err(format!("pattern count {text:?}"), expected));
    }
    if placement.boundary.is_some() {
        return Err(wire_err(
            "pattern boundary",
            "no boundary; it is not available",
        ));
    }
    require_choice("computeType", &placement.compute_type, "identical")?;
    require_choice("orientation", &placement.orientation, "identical")?;
    let positioning = &placement.positioning_method;
    require_choice("positioningMethod", positioning, "incremental")
}

fn require_choice(key: &str, value: &str, supported: &str) -> Result<(), DomainError> {
    if value.is_empty() || value == supported {
        return Ok(());
    }
    Err(wire_err(
        format!("pattern {key} {value:?}"),
        format!("{supported:?}"),
    ))
}

/// Read the occurrence numbers that the pattern leaves out.
pub(crate) fn suppressed_elements(
    placement: &PatternPlacement,
) -> Result<BTreeSet<u64>, DomainError> {
    let elements = placement.suppressed_elements.as_deref().unwrap_or_default();
    let element = |index: &i64| {
        let subject = format!("suppressedElements item {index}");
        u64::try_from(*index).map_err(|_| wire_err(subject, "a number of 1 or more"))
    };
    elements.iter().map(element).collect()
}

/// Read a count; zero means that the caller gave no count.
pub(crate) fn occurrence_count(value: i64, key: &str, default: u32) -> Result<u32, DomainError> {
    if value == 0 {
        return Ok(default);
    }
    u32::try_from(value).map_err(|_| wire_err(format!("{key} {value}"), "a positive count"))
}
