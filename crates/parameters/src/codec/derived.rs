// SPDX-License-Identifier: GPL-2.0-only

use super::{PackageCodecError, Value, codec_error, parameter_error};
use crate::parameter::{DerivedTableHealth, ParameterCollection};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct DerivedTableRecipe {
    id: i64,
    source_document: String,
    linked: Vec<String>,
    owned_by_feature: bool,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    local_names: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    failure: Option<LinkFailure>,
}

pub(super) fn restore_tables(
    model: Option<&Value>,
    schema: u32,
    parameters: &mut ParameterCollection<u64>,
) -> Result<(), PackageCodecError> {
    let section = model
        .and_then(Value::as_mapping)
        .and_then(|model| model.get("derivedParameterTables"));
    let records: Vec<DerivedTableRecipe> = match section {
        None | Some(Value::Null) => return Ok(()),
        Some(section) => serde_yaml_ng::from_value(section.clone()).map_err(codec_error)?,
    };
    for record in records {
        restore_table(record, schema, parameters)?;
    }
    Ok(())
}

fn restore_table(
    record: DerivedTableRecipe,
    schema: u32,
    parameters: &mut ParameterCollection<u64>,
) -> Result<(), PackageCodecError> {
    if schema < 3 && (!record.local_names.is_empty() || record.failure.is_some()) {
        return Err(PackageCodecError(format!(
            "derived table {} localNames in schema {schema}: expected schema 3",
            record.id
        )));
    }
    restore_table_names(&record, parameters)?;
    restore_failure(record.id, record.failure, parameters)
}

fn restore_table_names(
    r: &DerivedTableRecipe,
    parameters: &mut ParameterCollection<u64>,
) -> Result<(), PackageCodecError> {
    parameters
        .restore_derived_table_names(
            r.id,
            &r.source_document,
            &r.linked,
            r.owned_by_feature,
            &r.local_names,
        )
        .map_err(parameter_error)
}

fn restore_failure(
    id: i64,
    failure: Option<LinkFailure>,
    parameters: &mut ParameterCollection<u64>,
) -> Result<(), PackageCodecError> {
    let Some(failure) = failure else {
        return Ok(());
    };
    let missing = match &failure {
        LinkFailure::Unavailable => None,
        LinkFailure::Missing { parameters } => Some(parameters.as_slice()),
    };
    parameters
        .restore_derived_failure(id, missing)
        .map_err(parameter_error)
}

pub(super) fn capture_tables(
    parameters: &ParameterCollection<u64>,
) -> Result<(Value, bool), PackageCodecError> {
    let records = parameters
        .derived_tables()
        .iter()
        .map(|table| capture_table(parameters, table))
        .collect::<Result<Vec<_>, _>>()?;
    let extended = records
        .iter()
        .any(|record| !record.local_names.is_empty() || record.failure.is_some());
    Ok((
        serde_yaml_ng::to_value(records).map_err(codec_error)?,
        extended,
    ))
}

fn capture_table(
    parameters: &ParameterCollection<u64>,
    table: &crate::parameter::DerivedTable<u64>,
) -> Result<DerivedTableRecipe, PackageCodecError> {
    let local_names = capture_local_names(parameters, table.id)?;
    Ok(DerivedTableRecipe {
        id: table.id,
        source_document: table.source_document.clone(),
        linked: table.linked.clone(),
        owned_by_feature: table.owned_by_feature,
        local_names,
        failure: capture_failure(&table.health),
    })
}

fn capture_local_names(
    parameters: &ParameterCollection<u64>,
    table_id: i64,
) -> Result<BTreeMap<String, String>, PackageCodecError> {
    let refs = parameters
        .derived_references(table_id)
        .map_err(parameter_error)?;
    Ok(refs
        .into_iter()
        .filter(|r| r.parameter != r.source_parameter)
        .map(|r| (r.source_parameter, r.parameter))
        .collect())
}

fn capture_failure(health: &DerivedTableHealth) -> Option<LinkFailure> {
    match health {
        DerivedTableHealth::Unavailable => Some(LinkFailure::Unavailable),
        DerivedTableHealth::Missing(parameters) => Some(LinkFailure::Missing {
            parameters: parameters.clone(),
        }),
        _ => None,
    }
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "state", rename_all = "camelCase", deny_unknown_fields)]
enum LinkFailure {
    Unavailable,
    Missing { parameters: Vec<String> },
}
