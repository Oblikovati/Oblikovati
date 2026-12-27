// SPDX-License-Identifier: GPL-2.0-only
//! The saved form of the assembly state that only wire requests change: constraints, joints,
//! patterns, features, derives, and representations.

use crate::document_ops::{AssemblyWireState, WireAuxState};
use oblikovati_foundation::DomainError;
use serde_yaml_ng::{Mapping, Value};

/// The key in the `model` section. Files from the Go application do not have it.
const KEY: &str = "assemblyState";

/// Write the state, or remove the key when the document has only the defaults.
pub(crate) fn write(model: &mut Mapping, state: &AssemblyWireState) -> Result<(), DomainError> {
    if *state == AssemblyWireState::default() {
        let _ = model.remove(KEY);
        return Ok(());
    }
    let mut merged = to_mapping(state)?;
    merged.extend(to_mapping(&state.aux)?);
    let _ = model.insert(KEY.into(), Value::Mapping(merged));
    Ok(())
}

fn to_mapping<T: serde::Serialize>(item: &T) -> Result<Mapping, DomainError> {
    match serde_yaml_ng::to_value(item).map_err(refused)? {
        Value::Mapping(map) => Ok(map),
        _ => Err(DomainError::Validation {
            subject: format!("assembly.codec.{KEY}"),
            expected: "a YAML mapping for assembly wire state".into(),
        }),
    }
}

pub(crate) fn read(model: &Mapping) -> Result<AssemblyWireState, DomainError> {
    match model.get(KEY).filter(|value| !value.is_null()) {
        Some(value) => decode(value),
        None => Ok(AssemblyWireState::default()),
    }
}

fn decode(value: &Value) -> Result<AssemblyWireState, DomainError> {
    let mut state: AssemblyWireState = serde_yaml_ng::from_value(value.clone()).map_err(refused)?;
    state.aux = serde_yaml_ng::from_value::<WireAuxState>(value.clone()).map_err(refused)?;
    Ok(state)
}

fn refused(cause: serde_yaml_ng::Error) -> DomainError {
    DomainError::Validation {
        subject: format!("assembly.codec.{KEY}"),
        expected: format!("the constraints, joints, and features of an assembly: {cause}"),
    }
}

/// YAML and JSON keys are texts, thus the map with a pair as the key is saved as a list.
pub(crate) mod child_placements {
    use oblikovati_api::types::Matrix;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::collections::BTreeMap;

    type Placements = BTreeMap<(u64, String), Matrix>;

    pub(crate) fn serialize<S: Serializer>(map: &Placements, to: S) -> Result<S::Ok, S::Error> {
        let rows: Vec<(u64, &str, &Matrix)> = map
            .iter()
            .map(|((occurrence, child), placement)| (*occurrence, child.as_str(), placement))
            .collect();
        rows.serialize(to)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Placements, D::Error> {
        let rows = Vec::<(u64, String, Matrix)>::deserialize(from)?;
        let pairs = rows.into_iter();
        Ok(pairs
            .map(|(occurrence, child, placement)| ((occurrence, child), placement))
            .collect())
    }
}
