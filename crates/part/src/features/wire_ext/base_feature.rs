// SPDX-License-Identifier: GPL-2.0-only
//! Wire add and in-place edit of `nonParametricBaseFeature`, with its add-in lineage.
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        non_parametric_base::{
            BaseFeatureLineage, BrepBodyModel, NonParametricBaseDefinition,
            NonParametricBaseOutputType,
        },
        part::PartFeatureDefinition,
    },
    features::wire_helpers::wire_err,
};
use oblikovati_api::wire::featureargs::{
    KIND_NON_PARAMETRIC_BASE_FEATURE, NonParametricBaseFeature,
};
use oblikovati_foundation::DomainError;
use serde_json::Value;

fn parse_base_output(
    raw: &str,
    body_solid: bool,
    keep_current: Option<NonParametricBaseOutputType>,
) -> Result<NonParametricBaseOutputType, DomainError> {
    match raw.trim() {
        "" => Ok(keep_current
            .unwrap_or_else(|| NonParametricBaseOutputType::default_for_solid(body_solid))),
        text => NonParametricBaseOutputType::parse(text).map_err(base_err),
    }
}

/// Parse `features.add` for `kind = "nonParametricBaseFeature"`.
pub(crate) fn wire_add_non_parametric(
    doc: &PartDocument,
    eval: &PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let input = decode_args(p)?;
    let body = resolve_body(&input, eval)?
        .ok_or_else(|| base_err("bodyHandle or definition, got neither"))?;
    let output = parse_base_output(&input.output_type, body.solid, None)?;
    let lineage = BaseFeatureLineage {
        client_id: input.client_id.trim().to_owned(),
        client_feature_id: input.client_feature_id.trim().to_owned(),
        driving_parameters: parameter_ids(doc, input.driving_parameters.as_deref())?,
    };
    require_owned(&lineage)?;
    Ok((
        feature_name(doc, input.name),
        build(body, output, lineage, false)?,
    ))
}

fn updated_base_lineage(
    doc: &PartDocument,
    current: &NonParametricBaseDefinition,
    input: &NonParametricBaseFeature,
    has_driving: bool,
) -> Result<BaseFeatureLineage, DomainError> {
    let mut lineage = current.lineage().clone();
    keep_identity("clientId", &mut lineage.client_id, &input.client_id)?;
    keep_identity(
        "clientFeatureId",
        &mut lineage.client_feature_id,
        &input.client_feature_id,
    )?;
    if has_driving {
        lineage.driving_parameters = parameter_ids(doc, input.driving_parameters.as_deref())?;
    }
    require_owned(&lineage)?;
    Ok(lineage)
}

/// Apply the `args` merge patch of `features.edit` to a base feature.
///
/// An add-in regenerates its component here: the feature keeps its ID, its place in the history,
/// and its lineage. Example: `edit_non_parametric(doc, eval, &current, &patch)?`.
pub(crate) fn edit_non_parametric(
    doc: &PartDocument,
    eval: &PartEvaluationService,
    current: &NonParametricBaseDefinition,
    patch: &Value,
) -> Result<PartFeatureDefinition, DomainError> {
    if patch.get("name").is_some() {
        return Err(base_err("no name in an edit; use features.rename"));
    }
    let input = decode_args(patch)?;
    let has_params = patch.get("drivingParameters").is_some();
    let lineage = updated_base_lineage(doc, current, &input, has_params)?;
    let new_body = resolve_body(&input, eval)?;
    // A new body from the client is not the remainder of the deleted inputs.
    let is_broken = new_body.is_none() && current.is_history_broken();
    let body = new_body.unwrap_or_else(|| current.body_definition().clone());
    let keep = (body.solid == current.body_definition().solid).then(|| current.output_type());
    let output = parse_base_output(&input.output_type, body.solid, keep)?;
    build(body, output, lineage, is_broken)
}

/// Set the output type from its scalar code and keep the body and the lineage.
/// Example: `edit_base_output(&current, 1)?` makes a solid.
pub(crate) fn edit_base_output(
    current: &NonParametricBaseDefinition,
    code: i64,
) -> Result<PartFeatureDefinition, DomainError> {
    let output = match code {
        0 => NonParametricBaseOutputType::Surface,
        1 => NonParametricBaseOutputType::Solid,
        2 => NonParametricBaseOutputType::Composite,
        other => return Err(base_err(format!("outputType code in 0..=2, got {other}"))),
    };
    build(
        current.body_definition().clone(),
        output,
        current.lineage().clone(),
        current.is_history_broken(),
    )
}

fn base_err(expected: impl std::fmt::Display) -> DomainError {
    wire_err(KIND_NON_PARAMETRIC_BASE_FEATURE, expected)
}

fn decode_args(p: &Value) -> Result<NonParametricBaseFeature, DomainError> {
    serde_json::from_value(p.clone()).map_err(base_err)
}

fn build(
    body: BrepBodyModel,
    output: NonParametricBaseOutputType,
    lineage: BaseFeatureLineage,
    is_broken: bool,
) -> Result<PartFeatureDefinition, DomainError> {
    let definition = NonParametricBaseDefinition::new(body, output).map_err(base_err)?;
    Ok(PartFeatureDefinition::NonParametricBase(Box::new(
        definition
            .with_lineage(lineage)
            .with_broken_history(is_broken),
    )))
}

fn feature_name(doc: &PartDocument, raw: String) -> String {
    if raw.trim().is_empty() {
        format!("Base{}", doc.features().features().len() + 1)
    } else {
        raw
    }
}

fn resolve_body(
    input: &NonParametricBaseFeature,
    eval: &PartEvaluationService,
) -> Result<Option<BrepBodyModel>, DomainError> {
    match (input.body_handle, input.definition.as_deref()) {
        (0, definition) => Ok(definition.map(BrepBodyModel::from)),
        (handle, Some(_)) => Err(base_err(format!(
            "bodyHandle or definition, got both (bodyHandle {handle})"
        ))),
        (handle, None) => {
            let handle = i64::try_from(handle).map_err(base_err)?;
            let model = eval.transient_brep().model_for_handle(handle);
            model.map(Some).map_err(base_err)
        }
    }
}

fn parameter_ids(doc: &PartDocument, names: Option<&[String]>) -> Result<Vec<u64>, DomainError> {
    names
        .unwrap_or_default()
        .iter()
        .map(|name| {
            let id = doc.parameters().find(name.trim());
            id.ok_or_else(|| {
                base_err(format!(
                    "drivingParameters with existing parameters, got {name:?}"
                ))
            })
        })
        .collect()
}

/// An add-in finds its component again by the pair of IDs, so a component ID needs an owner.
fn require_owned(lineage: &BaseFeatureLineage) -> Result<(), DomainError> {
    if lineage.client_id.is_empty() && !lineage.client_feature_id.is_empty() {
        return Err(base_err(format!(
            "clientId together with clientFeatureId {:?}",
            lineage.client_feature_id
        )));
    }
    Ok(())
}

fn keep_identity(field: &str, stored: &mut String, given: &str) -> Result<(), DomainError> {
    let given = given.trim();
    if given.is_empty() || given == stored {
        return Ok(());
    }
    if !stored.is_empty() {
        return Err(base_err(format!(
            "unchanged {field} {stored:?}, got {given:?}"
        )));
    }
    given.clone_into(stored);
    Ok(())
}

#[cfg(test)]
#[path = "base_feature_tests.rs"]
mod tests;
