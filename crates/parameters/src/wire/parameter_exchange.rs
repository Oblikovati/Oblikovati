// SPDX-License-Identifier: GPL-2.0-only

//! Parameter-set XML exchange kept behind the automation boundary.

use crate::parameter::{ParameterCollection, ParameterState, ParameterValue, kind_name};
use oblikovati_api::{
    Error,
    types::USER_PARAM,
    wire::{ParameterExportResult, ParameterImportArgs, ParameterImportResult},
};
use quick_xml::{
    Reader,
    de::from_str,
    events::Event,
    se::{Serializer, to_string},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename = "parameters")]
struct ExchangeSet {
    #[serde(rename = "parameter", default)]
    parameters: Vec<ExchangeParameter>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct ExchangeParameter {
    #[serde(rename = "@name")]
    name: String,
    /// Only the file of the Parameters window has the kind; the API writes user parameters.
    #[serde(rename = "@kind", default, skip_serializing_if = "String::is_empty")]
    kind: String,
    #[serde(
        rename = "@valueType",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    value_type: String,
    #[serde(
        rename = "@expression",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    expression: String,
    #[serde(rename = "@text", default, skip_serializing_if = "String::is_empty")]
    text: String,
    #[serde(rename = "@bool", default, skip_serializing_if = "is_false")]
    boolean: bool,
    #[serde(rename = "@comment", default, skip_serializing_if = "String::is_empty")]
    comment: String,
    #[serde(rename = "@isKey", default, skip_serializing_if = "is_false")]
    is_key: bool,
    #[serde(
        rename = "@exposedAsProperty",
        default,
        skip_serializing_if = "is_false"
    )]
    exposed_as_property: bool,
}

/// Render user parameters in exchange XML; example: `export(&parameters)?`.
pub(super) fn export(
    parameters: &ParameterCollection<u64>,
) -> Result<ParameterExportResult, Error> {
    let parameters = parameters
        .ids()
        .iter()
        .filter_map(|id| parameters.get(*id))
        .filter(|state| state.kind == USER_PARAM)
        .map(export_parameter)
        .collect();
    let xml = to_string(&ExchangeSet { parameters })
        .map_err(|error| Error(format!("parameters.export: XML encoding failed: {error}")))?;
    Ok(ParameterExportResult { xml })
}

/// Render the parameters of each kind in a file; example: `export_file(&parameters, true)?`.
pub(super) fn export_file(
    parameters: &ParameterCollection<u64>,
    key_only: bool,
) -> Result<String, Error> {
    let states = parameters.ids().iter().filter_map(|id| parameters.get(*id));
    let states = states.filter(|state| state.annotations.is_key || !key_only);
    let parameters = states
        .map(|state| ExchangeParameter {
            kind: kind_name(state.kind).unwrap_or_default().into(),
            ..export_parameter(state)
        })
        .collect();
    write_file(&ExchangeSet { parameters })
}

fn write_file(set: &ExchangeSet) -> Result<String, Error> {
    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    let mut writer = Serializer::new(&mut xml);
    writer.indent(' ', 2);
    set.serialize(writer)
        .map_err(|error| Error(format!("parameter file: XML encoding failed: {error}")))?;
    xml.push('\n');
    Ok(xml)
}

/// Apply an XML document; example: `import(parameters, &mut alloc, request)?`.
pub(super) fn import(
    parameters: &mut ParameterCollection<u64>,
    allocate: &mut impl FnMut() -> Result<u64, Error>,
    request: ParameterImportArgs,
) -> Result<ParameterImportResult, Error> {
    let set = parse(&request.xml)?;
    let mut result = ParameterImportResult::default();
    for entry in set.parameters.into_iter().filter(is_authored) {
        apply_entry(parameters, allocate, entry, &mut result)?;
    }
    Ok(result)
}

/// The geometry or a different document owns the other values, thus no file can set them.
fn is_authored(entry: &ExchangeParameter) -> bool {
    !matches!(entry.kind.as_str(), "reference" | "derived")
}

fn export_parameter(state: &ParameterState<u64>) -> ExchangeParameter {
    let mut entry = ExchangeParameter {
        name: state.name.clone(),
        kind: String::new(),
        value_type: String::new(),
        expression: state.source.clone(),
        text: String::new(),
        boolean: false,
        comment: state.annotations.comment.clone(),
        is_key: state.annotations.is_key,
        exposed_as_property: state.annotations.exposed_as_property,
    };
    match &state.last_good_value {
        Some(ParameterValue::Text(text)) => set_text(&mut entry, text),
        Some(ParameterValue::Boolean(value)) => set_boolean(&mut entry, *value),
        Some(ParameterValue::Numeric(_)) | None => {}
    }
    entry
}

fn set_text(entry: &mut ExchangeParameter, text: &str) {
    entry.value_type = "text".into();
    entry.expression.clear();
    entry.text = text.into();
}

fn set_boolean(entry: &mut ExchangeParameter, value: bool) {
    entry.value_type = "boolean".into();
    entry.expression.clear();
    entry.boolean = value;
}

fn parse(xml: &str) -> Result<ExchangeSet, Error> {
    validate_root(xml)?;
    let set: ExchangeSet = from_str(xml).map_err(|error| {
        Error(format!(
            "parameters.import XML {xml:?}: expected a parameter-set document: {error}"
        ))
    })?;
    validate(&set)?;
    Ok(set)
}

fn validate_root(xml: &str) -> Result<(), Error> {
    let mut reader = Reader::from_str(xml);
    loop {
        match reader.read_event() {
            Ok(Event::Start(tag) | Event::Empty(tag)) => {
                return check_root_tag(tag.name().as_ref());
            }
            Ok(Event::Eof) => {
                return Err(Error(
                    "parameters.import XML: expected a <parameters> root".into(),
                ));
            }
            Ok(_) => {}
            Err(err) => return Err(xml_parse_error(xml, err)),
        }
    }
}

fn xml_parse_error(xml: &str, error: impl std::fmt::Display) -> Error {
    Error(format!(
        "parameters.import XML {xml:?}: expected a parameter-set document: {error}"
    ))
}

fn check_root_tag(name: &str) -> Result<(), Error> {
    if name == "parameters" {
        return Ok(());
    }
    Err(Error(format!(
        "parameters.import root {name:?}: expected <parameters>"
    )))
}

fn validate(set: &ExchangeSet) -> Result<(), Error> {
    let mut names = BTreeSet::new();
    for entry in &set.parameters {
        validate_entry(entry)?;
        if !names.insert(&entry.name) {
            return Err(Error(format!(
                "parameters.import name {:?}: expected one entry",
                entry.name
            )));
        }
    }
    Ok(())
}

fn validate_entry(entry: &ExchangeParameter) -> Result<(), Error> {
    if entry.name.is_empty() {
        return Err(Error(format!(
            "parameters.import expression {:?}: expected an entry name",
            entry.expression
        )));
    }
    match entry.value_type.as_str() {
        "" if !entry.expression.is_empty() => Ok(()),
        "" => Err(Error(format!(
            "parameters.import parameter {:?}: expected a numeric expression",
            entry.name
        ))),
        "text" | "boolean" => Ok(()),
        value_type => Err(Error(format!(
            "parameters.import valueType {value_type:?}: expected text, boolean, or empty for numeric"
        ))),
    }
}

fn apply_entry(
    parameters: &mut ParameterCollection<u64>,
    allocate: &mut impl FnMut() -> Result<u64, Error>,
    entry: ExchangeParameter,
    result: &mut ParameterImportResult,
) -> Result<(), Error> {
    let id = parameters.find(&entry.name);
    match id {
        Some(id) => update(parameters, id, &entry)?,
        None => create(parameters, allocate, &entry)?,
    }
    set_metadata(parameters, &entry)?;
    if id.is_some() {
        result.updated += 1;
    } else {
        result.added += 1;
    }
    Ok(())
}

fn create(
    parameters: &mut ParameterCollection<u64>,
    allocate: &mut impl FnMut() -> Result<u64, Error>,
    entry: &ExchangeParameter,
) -> Result<(), Error> {
    let id = allocate()?;
    let result = match entry.value_type.as_str() {
        "text" => parameters.insert_text(id, &entry.name, &entry.text),
        "boolean" => parameters.insert_boolean(id, &entry.name, entry.boolean),
        "" => parameters.insert_expression(id, &entry.name, USER_PARAM, &entry.expression),
        _ => unreachable!("validated value type"),
    };
    result.map_err(|error| {
        Error(format!(
            "parameters.import parameter {:?}: {error}",
            entry.name
        ))
    })
}

fn update(
    parameters: &mut ParameterCollection<u64>,
    id: u64,
    entry: &ExchangeParameter,
) -> Result<(), Error> {
    let result = match entry.value_type.as_str() {
        "text" => parameters.set_text(id, &entry.text),
        "boolean" => parameters.set_boolean(id, entry.boolean),
        "" => parameters.set_expression(id, &entry.expression),
        _ => unreachable!("validated value type"),
    };
    result.map_err(|error| {
        Error(format!(
            "parameters.import parameter {:?}: {error}",
            entry.name
        ))
    })
}

fn set_metadata(
    parameters: &mut ParameterCollection<u64>,
    entry: &ExchangeParameter,
) -> Result<(), Error> {
    let id = parameters
        .find(&entry.name)
        .expect("created or resolved parameter");
    let mut annotations = parameters
        .get(id)
        .expect("resolved parameter")
        .annotations
        .clone();
    annotations.comment = entry.comment.clone();
    annotations.is_key = entry.is_key;
    annotations.exposed_as_property = entry.exposed_as_property;
    parameters
        .set_annotations(id, annotations)
        .map_err(|error| Error(error.to_string()))
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[cfg(test)]
#[path = "parameter_exchange_tests.rs"]
mod tests;
