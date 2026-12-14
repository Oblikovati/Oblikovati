// SPDX-License-Identifier: GPL-2.0-only
//! Canonical argument schemas and unknown-key validation for `features.add` (#4213, #4215, #4218).
use oblikovati_api::{Error, json::JsonValue, wire::FeatureKindInfo};
use serde_json::{Map, Value, json};

mod geom;
mod keys;
mod registry;
mod surfacing_keys;

pub(super) struct FieldSpec {
    pub(super) name: &'static str,
    pub(super) ty: &'static str,
    pub(super) allowed: &'static [&'static str],
    pub(super) description: &'static str,
}

pub(super) struct KindSchema {
    pub(super) kind: &'static str,
    pub(super) summary: &'static str,
    pub(super) accepted: &'static [&'static str],
    pub(super) fields: &'static [FieldSpec],
}

pub(super) const fn field(name: &'static str, ty: &'static str) -> FieldSpec {
    FieldSpec {
        name,
        ty,
        allowed: &[],
        description: "",
    }
}

pub(super) const fn described_field(
    name: &'static str,
    ty: &'static str,
    description: &'static str,
) -> FieldSpec {
    FieldSpec {
        name,
        ty,
        allowed: &[],
        description,
    }
}

pub(super) const fn enum_field(
    name: &'static str,
    ty: &'static str,
    allowed: &'static [&'static str],
) -> FieldSpec {
    FieldSpec {
        name,
        ty,
        allowed,
        description: "",
    }
}

pub(super) const fn described_enum_field(
    name: &'static str,
    ty: &'static str,
    allowed: &'static [&'static str],
    description: &'static str,
) -> FieldSpec {
    FieldSpec {
        name,
        ty,
        allowed,
        description,
    }
}

/// Return the canonical list of supported feature kinds with JSON argument schemas.
pub fn feature_kind_infos() -> Vec<FeatureKindInfo> {
    registry::SCHEMAS
        .iter()
        .map(|entry| FeatureKindInfo {
            kind: entry.kind.into(),
            summary: entry.summary.into(),
            schema: JsonValue(Some(schema_object(entry))),
        })
        .collect()
}

/// Return the accepted top-level JSON argument keys for a supported feature kind.
pub fn accepted_keys(kind: &str) -> Option<&'static [&'static str]> {
    registry::SCHEMAS
        .iter()
        .find(|entry| entry.kind == kind)
        .map(|entry| entry.accepted)
}

/// Return the canonical list of supported feature kind names for error messages (#4362).
pub(crate) fn supported_feature_kinds() -> Vec<&'static str> {
    registry::SCHEMAS.iter().map(|entry| entry.kind).collect()
}

/// Reject unknown top-level argument keys before any model mutation occurs (#4215).
pub(crate) fn validate_feature_args(kind: &str, args: &Option<Value>) -> Result<(), Error> {
    let Some(accepted) = accepted_keys(kind) else {
        return Ok(());
    };
    let Some(value) = args else {
        return Ok(());
    };
    let Some(map) = value.as_object() else {
        if value.is_null() {
            return Ok(());
        }
        return Err(Error(format!("{kind} arguments: expected a JSON object")));
    };
    for key in map.keys() {
        if key == "parameterExpressions" && crate::surfacing::is_surfacing_kind(kind) {
            continue;
        }
        if !accepted.contains(&key.as_str()) {
            return Err(Error(format!(
                "{kind} argument {key:?}: unknown key; accepted keys are {accepted:?}"
            )));
        }
    }
    Ok(())
}

fn schema_object(entry: &KindSchema) -> Value {
    let mut properties = Map::new();
    for &key in entry.accepted {
        let spec = entry.fields.iter().find(|field| field.name == key);
        let prop = match spec {
            Some(field)
                if matches!(
                    key,
                    "toFaceGeom" | "fromFaceGeom" | "toFaceGeom2" | "referenceFaceGeom"
                ) && field.ty == "object" =>
            {
                geom::face_selector_schema()
            }
            Some(field) => {
                let mut obj = Map::new();
                if !field.ty.is_empty() {
                    obj.insert("type".into(), json!(field.ty));
                }
                if !field.allowed.is_empty() {
                    obj.insert("enum".into(), json!(field.allowed));
                }
                if !field.description.is_empty() {
                    obj.insert("description".into(), json!(field.description));
                }
                Value::Object(obj)
            }
            None => json!({}),
        };
        properties.insert(key.into(), prop);
    }
    json!({
        "type": "object",
        "additionalProperties": false,
        "properties": properties,
    })
}
