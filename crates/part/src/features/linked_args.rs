// SPDX-License-Identifier: GPL-2.0-only
//! Model parameters for the sizes that drive a feature (#4425, #4432).
//!
//! A definition stores a number or a parameter. Thus `width / 2` needs a parameter of its own; as a
//! number it does not follow `width`. A literal such as `1 in` gets one too: the Parameters window,
//! an expression, and a model-state table can then use its name.
use super::{add_registry::AddedFeature, arg_schema::FEATURE_NAME, wire_helpers::wire_err};
use crate::{document::PartDocument, feature::part::PartFeatureDefinition};
use oblikovati_foundation::{Dimension, DomainError, FeatureReadKey};
use serde_json::{Value, json};

/// If the sizes of a request become model parameters.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SizeLinks {
    /// A new feature, or an edit: each size gets a parameter, as in Inventor (#4432).
    Make,
    /// The request must give the feature as it is, for example one of an old document.
    Keep,
}

/// Make a definition whose sizes are new model parameters, `d0`, `d1`, and so on.
///
/// A trial in a copy of the part shows which texts the definition reads as a size. All other
/// arguments, for example the text of an engraving, stay as they are.
pub(crate) fn define_with_sizes(
    doc: &mut PartDocument,
    args: &Value,
    links: SizeLinks,
    mut build: impl FnMut(&mut PartDocument, &Value) -> AddedFeature,
) -> AddedFeature {
    let (found, mut trial) = (sizes(doc, args, links), doc.clone());
    let (tried, ids) = with_parameters(&mut trial, args, &found)?;
    let made = match build(&mut trial, &tried) {
        Ok(made) => made,
        Err(cause) => return Err(as_typed(cause, build(&mut doc.clone(), args))),
    };
    let kept = filter_read_sizes(&found, ids, &made.1);
    if kept.len() == found.len() {
        *doc = trial;
        return Ok(made);
    }
    let (args, _) = with_parameters(doc, args, &kept)?;
    build(doc, &args)
}

/// The refusal of a trial names `d1`, which the user never saw. The typed text gives the same
/// refusal with the value of the user.
fn as_typed(cause: DomainError, typed: AddedFeature) -> DomainError {
    typed.err().unwrap_or(cause)
}

fn filter_read_sizes(
    found: &[(String, String)],
    ids: Vec<u64>,
    definition: &PartFeatureDefinition,
) -> Vec<(String, String)> {
    let reads = definition.reads();
    let is_read = |id: u64| reads.keys().contains(&FeatureReadKey::Parameter(id));
    let read = found.iter().zip(ids).filter(|(_, id)| is_read(*id));
    read.map(|(size, _)| size.clone()).collect()
}

/// The place (a JSON pointer) and the text of each length or angle, also in the rows of a list,
/// for example `/edgeSets/0/radius`.
fn sizes(doc: &PartDocument, args: &Value, links: SizeLinks) -> Vec<(String, String)> {
    if links == SizeLinks::Keep {
        return Vec::new();
    }
    let mut texts = Vec::new();
    collect_texts(args, String::new(), &mut texts);
    let name = pointer_step(FEATURE_NAME);
    let bore = is_threaded_bore(args).then(|| pointer_step("diameter"));
    texts.retain(|(place, text)| {
        *place != name && Some(place) != bore.as_ref() && is_size(doc, text)
    });
    texts
}

/// The thread gives the bore of a tapped hole, thus a parameter must not change it.
fn is_threaded_bore(args: &Value) -> bool {
    ["tap", "designation"]
        .iter()
        .all(|key| args[*key].is_string())
}

/// The depth is that of the request, which the JSON reader limits.
pub(crate) fn collect_texts(value: &Value, place: String, found: &mut Vec<(String, String)>) {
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

/// The name of a parameter is not a size of its own: the feature follows that parameter.
fn is_size(doc: &PartDocument, text: &str) -> bool {
    let parameters = doc.parameters();
    if parameters.find(text).is_some() {
        return false;
    }
    let value = parameters.evaluate_expression(text);
    value.is_ok_and(|size| matches!(size.dimension, Dimension::Length | Dimension::Angle))
}

fn with_parameters(
    doc: &mut PartDocument,
    args: &Value,
    sizes: &[(String, String)],
) -> Result<(Value, Vec<u64>), DomainError> {
    let mut linked = args.clone();
    let mut ids = Vec::with_capacity(sizes.len());
    for (place, text) in sizes {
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
