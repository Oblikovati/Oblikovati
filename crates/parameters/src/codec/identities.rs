// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn restore_ids(
    package: &RawDocumentPackage,
    records: &[ParameterRecipe],
) -> Result<(Vec<u64>, RecipeIdAllocator), PackageCodecError> {
    let model = package.root().get("model");
    let bindings = model.and_then(|model| model.get("parameterIds"));
    let mark = model.and_then(|model| model.get("parameterHighWater"));
    if bindings.is_none() && mark.is_none() {
        return default_ids(records.len());
    }
    let (Some(bindings), Some(mark)) = (bindings, mark) else {
        return Err(missing_reservation_metadata());
    };
    if package.manifest().schema_version < 3 {
        return Err(missing_reservation_metadata());
    }
    restore_reserved_ids(bindings, mark, records)
}

fn default_ids(count: usize) -> Result<(Vec<u64>, RecipeIdAllocator), PackageCodecError> {
    let ids: Vec<_> = (1..=count as u64).collect();
    let allocator = RecipeIdAllocator::restore(None, &ids).map_err(parameter_error)?;
    Ok((ids, allocator))
}

fn missing_reservation_metadata() -> PackageCodecError {
    PackageCodecError(
        "parameter reservation metadata: expected schema 3 with both parameterIds and parameterHighWater".into(),
    )
}

fn restore_reserved_ids(
    bindings: &Value,
    mark: &Value,
    records: &[ParameterRecipe],
) -> Result<(Vec<u64>, RecipeIdAllocator), PackageCodecError> {
    let bindings: BTreeMap<String, u64> =
        serde_yaml_ng::from_value(bindings.clone()).map_err(codec_error)?;
    let expected: BTreeSet<_> = records.iter().map(|r| &r.name).collect();
    if bindings.keys().collect::<BTreeSet<_>>() != expected {
        return Err(PackageCodecError(format!(
            "parameterIds keys {:?}: expected exactly the saved parameter names",
            bindings.keys()
        )));
    }
    let ids: Vec<_> = records.iter().map(|r| bindings[&r.name]).collect();
    let alloc =
        RecipeIdAllocator::restore(Some(unsigned_mark(mark)?), &ids).map_err(parameter_error)?;
    Ok((ids, alloc))
}

fn unsigned_mark(value: &Value) -> Result<u64, PackageCodecError> {
    value.as_u64().ok_or_else(|| {
        PackageCodecError(format!(
            "parameterHighWater {value:?}: expected an unsigned 64-bit integer"
        ))
    })
}

pub(super) fn capture_ids(
    model: &mut serde_yaml_ng::Mapping,
    parameters: &ParameterCollection<u64>,
    requested: Option<u64>,
) -> Result<(), PackageCodecError> {
    let mark = validated_high_water(model, parameters, requested)?;
    let bindings: BTreeMap<_, _> = parameters
        .ids()
        .iter()
        .map(|&id| (parameters.get(id).expect("owned ID").name.clone(), id))
        .collect();
    model.insert(
        "parameterIds".into(),
        serde_yaml_ng::to_value(bindings).map_err(codec_error)?,
    );
    model.insert("parameterHighWater".into(), mark.into());
    Ok(())
}

fn validated_high_water(
    model: &serde_yaml_ng::Mapping,
    parameters: &ParameterCollection<u64>,
    requested: Option<u64>,
) -> Result<u64, PackageCodecError> {
    let prior = model
        .get("parameterHighWater")
        .map(unsigned_mark)
        .transpose()?
        .unwrap_or(0);
    let live = parameters.ids().iter().copied().max().unwrap_or(0);
    let minimum = live.max(prior);
    let mark = requested.unwrap_or(minimum);
    if mark < minimum {
        return Err(PackageCodecError(format!(
            "parameterHighWater {mark}: expected at least live/retained mark {minimum}"
        )));
    }
    Ok(mark)
}

impl ParameterCodec {
    /// Persist live parameter bindings and the permanent reservation mark together.
    pub fn with_parameter_reservations(
        package: &RawDocumentPackage,
        parameters: &ParameterCollection<u64>,
        mark: u64,
    ) -> Result<RawDocumentPackage, PackageCodecError> {
        let previous = Self::restore_document_parameters(package)?.ids.high_water();
        if mark < previous {
            return Err(PackageCodecError(format!(
                "parameterHighWater {mark}: expected at least retained mark {previous}"
            )));
        }
        let mut candidate = package.clone();
        let mut model = clone_model_mapping(&candidate);
        capture_ids(&mut model, parameters, Some(mark))?;
        if mark == 0 && candidate.manifest_mut().schema_version == 2 {
            return Ok(candidate);
        }
        write_reserved_model(&mut candidate, model)?;
        Ok(candidate)
    }
}

fn clone_model_mapping(package: &RawDocumentPackage) -> serde_yaml_ng::Mapping {
    package
        .root()
        .get("model")
        .and_then(Value::as_mapping)
        .cloned()
        .unwrap_or_default()
}

fn write_reserved_model(
    candidate: &mut RawDocumentPackage,
    model: serde_yaml_ng::Mapping,
) -> Result<(), PackageCodecError> {
    candidate.manifest_mut().schema_version = 3;
    candidate
        .root_mut()
        .insert("schemaVersion".into(), 3u32.into());
    candidate
        .root_mut()
        .insert("model".into(), Value::Mapping(model));
    ParameterCodec::restore_document_parameters(candidate)?;
    Ok(())
}
