// SPDX-License-Identifier: GPL-2.0-only
//! The iProperties in a document file. Parts, assemblies, and drawings have the same section.

use crate::{PackageCodecError, RawDocumentPackage, decode_base64};
use base64::{Engine, engine::general_purpose::STANDARD};
use oblikovati_api::{json::Bytes, types::VariantValue};
use oblikovati_foundation::DocumentProperties;
use serde::{Deserialize, Serialize};
use serde_yaml_ng::{Mapping, Value};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct PropertyRecipe {
    set: String,
    name: String,
    #[serde(rename = "type")]
    kind: String,
    value: String,
}

/// Read the iProperties from the section `model.properties`.
/// Example: `let properties = read_document_properties(&package)?;`.
pub fn read_document_properties(
    pkg: &RawDocumentPackage,
) -> Result<DocumentProperties, PackageCodecError> {
    let section = pkg
        .root()
        .get("model")
        .and_then(Value::as_mapping)
        .and_then(|m| m.get("properties"));
    let records: Vec<PropertyRecipe> = match section {
        None | Some(Value::Null) => Vec::new(),
        Some(section) => serde_yaml_ng::from_value(section.clone()).map_err(codec_err)?,
    };
    let mut props = DocumentProperties::default();
    for rec in records {
        let val = decode_property_value(&rec)?;
        props.put(&rec.set, &rec.name, val).map_err(codec_err)?;
    }
    Ok(props)
}

/// Write the iProperties to the section `model.properties`; no properties remove the section.
/// Example: `write_document_properties(package.root_mut(), &properties)?;`.
pub fn write_document_properties(
    root: &mut Mapping,
    props: &DocumentProperties,
) -> Result<(), PackageCodecError> {
    let records = collect_property_records(props)?;
    let mut model = root
        .get("model")
        .and_then(Value::as_mapping)
        .cloned()
        .unwrap_or_default();
    if records.is_empty() {
        // The package still has the section of the file, and a removed property must not come back.
        if model.remove("properties").is_some() {
            root.insert("model".into(), Value::Mapping(model));
        }
        return Ok(());
    }
    model.insert(
        "properties".into(),
        serde_yaml_ng::to_value(records).map_err(codec_err)?,
    );
    root.insert("model".into(), Value::Mapping(model));
    Ok(())
}

fn collect_property_records(
    props: &DocumentProperties,
) -> Result<Vec<PropertyRecipe>, PackageCodecError> {
    let mut records = Vec::new();
    for set in props.sets() {
        for prop in set.properties() {
            let (kind, value) = encode_property_value(&prop.value)?;
            records.push(PropertyRecipe {
                set: set.name.clone(),
                name: prop.name.clone(),
                kind: kind.into(),
                value,
            });
        }
    }
    Ok(records)
}

fn decode_property_value(rec: &PropertyRecipe) -> Result<VariantValue, PackageCodecError> {
    decode_variant_value(
        &format!("property {}/{}", rec.set, rec.name),
        &rec.kind,
        &rec.value,
    )
}

pub(crate) fn decode_variant_value(
    label: &str,
    kind: &str,
    value: &str,
) -> Result<VariantValue, PackageCodecError> {
    let parsed = match kind {
        "boolean" => parse_bool(value).map(VariantValue::Boolean),
        "integer" => value.parse().ok().map(VariantValue::Integer),
        "double" => parse_finite_f64(value).map(VariantValue::Double),
        "string" => Some(VariantValue::String(value.to_owned())),
        "bytes" => Some(decode_bytes_property(label, value)?),
        _ => None,
    };
    let msg = || {
        format!(
            "{label} with value {value:?}: expected type boolean, integer, double, string, or bytes, not {kind:?}"
        )
    };
    parsed.ok_or_else(|| PackageCodecError::new(msg()))
}

fn parse_finite_f64(value: &str) -> Option<f64> {
    value.parse::<f64>().ok().filter(|v| v.is_finite())
}

fn decode_bytes_property(name: &str, value: &str) -> Result<VariantValue, PackageCodecError> {
    let bytes = decode_base64(name, value)?;
    Ok(VariantValue::Bytes(Bytes(
        (!bytes.is_empty()).then_some(bytes),
    )))
}

pub(crate) fn encode_property_value(
    val: &VariantValue,
) -> Result<(&'static str, String), PackageCodecError> {
    match val {
        VariantValue::Boolean(b) => Ok(("boolean", b.to_string())),
        VariantValue::Integer(i) => Ok(("integer", i.to_string())),
        VariantValue::Double(d) if d.is_finite() => Ok(("double", d.to_string())),
        VariantValue::String(s) => Ok(("string", s.clone())),
        VariantValue::Bytes(b) => {
            Ok(("bytes", STANDARD.encode(b.0.as_deref().unwrap_or_default())))
        }
        other => Err(PackageCodecError::new(format!(
            "property value {other:?}: expected a boolean, a number, a text, or bytes"
        ))),
    }
}

fn parse_bool(text: &str) -> Option<bool> {
    match text {
        "1" | "t" | "T" | "TRUE" | "true" | "True" => Some(true),
        "0" | "f" | "F" | "FALSE" | "false" | "False" => Some(false),
        _ => None,
    }
}

fn codec_err(err: impl std::fmt::Display) -> PackageCodecError {
    PackageCodecError::new(err.to_string())
}

#[cfg(test)]
#[path = "document_properties_tests.rs"]
mod tests;
