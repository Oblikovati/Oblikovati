// SPDX-License-Identifier: GPL-2.0-only

use crate::parameter::{ParameterCollection, ParameterHealth};
use oblikovati_foundation::{RecipeIdAllocator, UnitsOfMeasure};
use oblikovati_storage::{PackageCodecError, RawDocumentPackage};
use serde_yaml_ng::Value;

mod derived;
mod diagnostics;
mod export;
mod groups;
mod identities;
mod measured;
mod property;
mod record;
mod reservations;
mod settings;
mod tolerance;
mod units;
use record::ParameterRecipe;

/// Private `.opd` parameter & unit section codec owned by `oblikovati-parameters`.
pub struct ParameterCodec;

pub(super) fn codec_error(error: impl std::fmt::Display) -> PackageCodecError {
    PackageCodecError(format!("package YAML: {error}"))
}

/// A reconstructed table and its document-owned identity allocator.
#[derive(Debug)]
pub struct RestoredParameters {
    pub parameters: ParameterCollection<u64>,
    pub ids: RecipeIdAllocator,
    pub derived_high_water: i64,
}

impl ParameterCodec {
    /// Decode stored units before any expression or geometry is reconstructed.
    pub fn document_units(
        package: &RawDocumentPackage,
    ) -> Result<UnitsOfMeasure, PackageCodecError> {
        units::document_units(package)
    }

    /// Encode document units into the YAML section map.
    pub fn capture_units(units_val: &UnitsOfMeasure) -> Result<Value, PackageCodecError> {
        units::capture_units(units_val)
    }

    /// Verify working scale is preserved when retaining existing model sections.
    pub fn require_preserved_scale(
        package: &RawDocumentPackage,
        units_val: &UnitsOfMeasure,
    ) -> Result<(), PackageCodecError> {
        units::require_preserved_scale(package, units_val)
    }

    /// Restore parameters with the working scale and preferences saved in this document.
    pub fn restore_document_parameters(
        package: &RawDocumentPackage,
    ) -> Result<RestoredParameters, PackageCodecError> {
        Self::restore_parameters(package, Self::document_units(package)?)
    }

    /// Build a new parameter table; errors never modify an existing live table.
    pub fn restore_parameters(
        package: &RawDocumentPackage,
        units_val: UnitsOfMeasure,
    ) -> Result<RestoredParameters, PackageCodecError> {
        let records = parameter_records(package)?;
        check_schema_features(package.manifest().schema_version, &records)?;
        let mut restored = restore_records(package, units_val, &records)?;
        restore_metadata(package, &records, &mut restored)?;
        restored.parameters.drain_changed();
        Ok(restored)
    }
}

fn check_schema_features(
    schema_version: u32,
    records: &[ParameterRecipe],
) -> Result<(), PackageCodecError> {
    if schema_version < 3
        && records
            .iter()
            .any(|r| r.expression_context.is_some() || r.built_in.is_some())
    {
        return Err(PackageCodecError(format!(
            "scalar expressionContext or builtIn in document schema {schema_version}: expected document schema 3"
        )));
    }
    Ok(())
}

fn restore_records(
    package: &RawDocumentPackage,
    units_val: UnitsOfMeasure,
    records: &[ParameterRecipe],
) -> Result<RestoredParameters, PackageCodecError> {
    let (live_ids, ids) = identities::restore_ids(package, records)?;
    let mut parameters = ParameterCollection::new(units_val);
    for (record, id) in records.iter().zip(live_ids) {
        record.restore(id, &mut parameters)?;
    }
    Ok(RestoredParameters {
        parameters,
        ids,
        derived_high_water: 0,
    })
}

fn restore_metadata(
    package: &RawDocumentPackage,
    records: &[ParameterRecipe],
    restored: &mut RestoredParameters,
) -> Result<(), PackageCodecError> {
    let schema = package.manifest().schema_version;
    let model = package.root().get("model");
    groups::restore_groups(model, &mut restored.parameters)?;
    settings::restore_settings(model, &mut restored.parameters)?;
    derived::restore_tables(model, schema, &mut restored.parameters)?;
    validate_health(&restored.parameters, schema >= 3)?;
    tolerance::restore_tolerances(records, &mut restored.parameters, schema)?;
    restored.derived_high_water = reservations::restore_mark(package, &restored.parameters)?;
    Ok(())
}

fn parameter_records(
    package: &RawDocumentPackage,
) -> Result<Vec<ParameterRecipe>, PackageCodecError> {
    let Some(model) = package.root().get("model").and_then(Value::as_mapping) else {
        return Ok(Vec::new());
    };
    match model.get("parameters") {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(records) => serde_yaml_ng::from_value(records.clone()).map_err(codec_error),
    }
}

fn validate_health(
    parameters: &ParameterCollection<u64>,
    allow_failure: bool,
) -> Result<(), PackageCodecError> {
    for id in parameters.ids() {
        let state = parameters.get(*id).expect("owned parameter ID");
        let cycle = matches!(
            state.health,
            ParameterHealth::Failed(crate::parameter::ParameterFailure::Cycle(_))
        );
        if cycle || (!allow_failure && !matches!(state.health, ParameterHealth::Healthy)) {
            return Err(PackageCodecError(format!(
                "restored parameter {:?} has {:?}: expected resolved, finite, acyclic values",
                state.name, state.health
            )));
        }
    }
    Ok(())
}

fn parameter_error(error: impl std::fmt::Display) -> PackageCodecError {
    PackageCodecError(format!("parameter recipe: {error}"))
}
