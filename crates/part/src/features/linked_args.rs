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
    let kept = filter_read_expressions(found, ids, &definition);
    Ok(with_parameters(doc, args, &kept)?.0)
}

fn filter_read_expressions(
    found: Vec<(String, String)>,
    ids: Vec<u64>,
    definition: &PartFeatureDefinition,
) -> Vec<(String, String)> {
    let reads = definition.reads();
    found
        .into_iter()
        .zip(ids)
        .filter(|(_, id)| reads.keys().contains(&FeatureReadKey::Parameter(*id)))
        .map(|(argument, _)| argument)
        .collect()
}

/// The place (a JSON pointer) and the text of each length or angle that is an expression of
/// parameters, also in the rows of a list, for example `/edgeSets/0/radius`.
fn expressions(doc: &PartDocument, args: &Value) -> Vec<(String, String)> {
    let mut texts = Vec::new();
    collect_texts(args, String::new(), &mut texts);
    let name = pointer_step(FEATURE_NAME);
    texts.retain(|(place, text)| *place != name && is_linked_expression(doc, text));
    texts
}

/// The depth is that of the request, which the JSON reader limits.
fn collect_texts(value: &Value, place: String, found: &mut Vec<(String, String)>) {
    match value {
        Value::String(text) => found.push((place, text.trim().to_owned())),
        Value::Array(rows) => {
            for (index, row) in rows.iter().enumerate() {
                collect_texts(row, format!("{place}/{index}"), found);
            }
        }
        Value::Object(fields) => {
            for (key, field) in fields {
                collect_texts(field, place.clone() + &pointer_step(key), found);
            }
        }
        _ => {}
    }
}

/// One step of a JSON pointer (RFC 6901): `~` and `/` in a key have an escape.
fn pointer_step(key: &str) -> String {
    format!("/{}", key.replace('~', "~0").replace('/', "~1"))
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
    for (place, text) in expressions {
        let (id, name, _) = doc.add_model_parameter(text)?;
        let argument = linked.pointer_mut(place);
        *argument.ok_or_else(|| wire_err(place, "a place in the arguments"))? = json!(name);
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
        if let FeatureReadKey::Parameter(id) = key {
            adopt_one_parameter(doc, copy, *id, &mut names)?;
        }
    }
    Ok(names)
}

fn adopt_one_parameter(
    doc: &mut PartDocument,
    copy: &PartDocument,
    id: u64,
    names: &mut Vec<String>,
) -> Result<(), DomainError> {
    if doc.parameters().get(id).is_some() {
        return Ok(());
    }
    let made = copy
        .parameters()
        .get(id)
        .ok_or_else(|| wire_err(format!("parameter {id}"), "a parameter"))?;
    let (added, name, _) = doc.add_model_parameter(&made.source)?;
    names.push(name);
    verify_adopted_id(doc, names, added, id)
}

fn verify_adopted_id(
    doc: &mut PartDocument,
    names: &[String],
    added: u64,
    expected: u64,
) -> Result<(), DomainError> {
    if added == expected {
        return Ok(());
    }
    remove_parameters(doc, names)?;
    let subject = format!("parameter {added} of an edited feature");
    Err(wire_err(subject, format!("the number {expected}")))
}

/// Remove the parameters of an edit that did not succeed.
pub(crate) fn remove_parameters(
    doc: &mut PartDocument,
    names: &[String],
) -> Result<(), DomainError> {
    names.iter().try_for_each(|name| doc.remove_parameter(name))
}
