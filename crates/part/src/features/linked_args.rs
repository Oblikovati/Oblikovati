// SPDX-License-Identifier: GPL-2.0-only
//! Model parameters for the expressions that drive a feature (#4425).
//!
//! A definition stores a number or a parameter. Thus `width / 2` needs a parameter of its own; as a
//! number it does not follow `width`.
use super::{arg_schema::FEATURE_NAME, wire_helpers::wire_err};
use crate::{document::PartDocument, feature::part::PartFeatureDefinition};
use oblikovati_foundation::{Dimension, DomainError, FeatureReadKey};
use oblikovati_parameters::Expression;
use serde_json::{Value, json};

/// Replace each expression that `build` keeps in its definition by a new model parameter.
///
/// A trial in a copy of the part shows which expressions the definition reads. All other
/// arguments, for example the text of an engraving, stay as they are.
pub(crate) fn link_expressions(
    doc: &mut PartDocument,
    args: &Value,
    build: impl FnOnce(&mut PartDocument, &Value) -> Result<PartFeatureDefinition, DomainError>,
) -> Result<Value, DomainError> {
    let found = expressions(doc, args);
    if found.is_empty() {
        return Ok(args.clone());
    }
    let mut trial = doc.clone();
    let (tried, ids) = with_parameters(&mut trial, args, &found)?;
    let definition = build(&mut trial, &tried)?;
    let reads = definition.reads();
    let is_read = |id: &u64| reads.keys().contains(&FeatureReadKey::Parameter(*id));
    let kept = found.into_iter().zip(ids);
    let kept: Vec<_> = kept
        .filter(|(_, id)| is_read(id))
        .map(|(argument, _)| argument)
        .collect();
    Ok(with_parameters(doc, args, &kept)?.0)
}

/// The arguments with a length or an angle that is an expression of parameters.
fn expressions(doc: &PartDocument, args: &Value) -> Vec<(String, String)> {
    let given = args.as_object().into_iter().flatten();
    let texts = given.filter_map(|(key, value)| Some((key, value.as_str()?.trim())));
    texts
        .filter(|(key, text)| *key != FEATURE_NAME && is_linked_expression(doc, text))
        .map(|(key, text)| (key.clone(), text.to_owned()))
        .collect()
}

fn is_linked_expression(doc: &PartDocument, text: &str) -> bool {
    let parameters = doc.parameters();
    if parameters.find(text).is_some() {
        return false;
    }
    let parsed = Expression::parse(text, parameters.units());
    let has_names = parsed.is_ok_and(|expression| !expression.references().is_empty());
    let is_size = |dimension| matches!(dimension, Dimension::Length | Dimension::Angle);
    let value = parameters.evaluate_expression(text);
    has_names && value.is_ok_and(|quantity| is_size(quantity.dimension))
}

fn with_parameters(
    doc: &mut PartDocument,
    args: &Value,
    expressions: &[(String, String)],
) -> Result<(Value, Vec<u64>), DomainError> {
    let mut linked = args.clone();
    let mut ids = Vec::with_capacity(expressions.len());
    for (key, text) in expressions {
        let (id, name, _) = doc.add_model_parameter(text)?;
        linked[key] = json!(name);
        ids.push(id);
    }
    Ok((linked, ids))
}

/// Add to `doc` the parameters that an edit made in `copy`, and give their names.
///
/// The two parts have the same next number, because the copy was made for this edit.
pub(crate) fn adopt_parameters(
    doc: &mut PartDocument,
    copy: &PartDocument,
    definition: &PartFeatureDefinition,
) -> Result<Vec<String>, DomainError> {
    let reads = definition.reads();
    let mut names = Vec::new();
    for key in reads.keys() {
        let FeatureReadKey::Parameter(id) = key else {
            continue;
        };
        if doc.parameters().get(*id).is_some() {
            continue;
        }
        let made = copy.parameters().get(*id);
        let made = made.ok_or_else(|| wire_err(format!("parameter {id}"), "a parameter"))?;
        let (added, name, _) = doc.add_model_parameter(&made.source)?;
        names.push(name);
        if added != *id {
            remove_parameters(doc, &names)?;
            let subject = format!("parameter {added} of an edited feature");
            return Err(wire_err(subject, format!("the number {id}")));
        }
    }
    Ok(names)
}

/// Remove the parameters of an edit that did not succeed.
pub(crate) fn remove_parameters(
    doc: &mut PartDocument,
    names: &[String],
) -> Result<(), DomainError> {
    names.iter().try_for_each(|name| doc.remove_parameter(name))
}
