// SPDX-License-Identifier: GPL-2.0-only
mod assignments;
mod merge;
mod records;
use crate::assets::DocumentAssets;
pub(crate) use merge::merge_asset_entries;
use oblikovati_storage::{PackageCodecError, RawDocumentPackage};
use records::AssetRecipe;
pub(crate) use records::stored_record;
pub(crate) use records::{decode_appearance_definitions, decode_material_definitions};
use serde_yaml_ng::{Mapping, Value};

pub(crate) fn restore_assets(
    package: &RawDocumentPackage,
) -> Result<DocumentAssets, PackageCodecError> {
    let section = asset_section(package);
    let recipe: AssetRecipe = serde_yaml_ng::from_value(section).map_err(asset_error)?;
    recipe
        .restore(package.manifest().schema_version)
        .map_err(asset_error)
}

pub(crate) fn with_assets(
    package: &RawDocumentPackage,
    assets: &DocumentAssets,
) -> Result<RawDocumentPackage, PackageCodecError> {
    let before = restore_assets(package)?;
    if &before == assets && !contains_legacy_appearances(package) {
        return Ok(package.clone());
    }
    let recipe = AssetRecipe::capture(assets).map_err(asset_error)?;
    let mut candidate = updated_asset_recipe(package, &before, assets, &recipe)?;
    promote_occurrence_schema(&mut candidate, &recipe);
    if restore_assets(&candidate)? != *assets {
        return Err(asset_error(
            "asset export: expected an exact definition/assignment round trip",
        ));
    }
    Ok(candidate)
}

fn promote_occurrence_schema(candidate: &mut RawDocumentPackage, recipe: &AssetRecipe) {
    if recipe
        .assignments
        .as_ref()
        .is_some_and(assignments::AssignmentRecipe::has_occurrences)
    {
        candidate.manifest_mut().schema_version = 3;
        candidate
            .root_mut()
            .insert("schemaVersion".into(), 3u32.into());
    }
}

fn updated_asset_recipe(
    package: &RawDocumentPackage,
    before: &DocumentAssets,
    after: &DocumentAssets,
    recipe: &AssetRecipe,
) -> Result<RawDocumentPackage, PackageCodecError> {
    let mut candidate = package.clone();
    let mut model = model_mapping(&candidate);
    let section = updated_asset_section(package, before, after, recipe)?;
    if section.as_mapping().is_some_and(Mapping::is_empty) {
        model.remove("materials");
    } else {
        model.insert("materials".into(), section);
    }
    candidate
        .root_mut()
        .insert("model".into(), Value::Mapping(model));
    Ok(candidate)
}

fn model_mapping(package: &RawDocumentPackage) -> Mapping {
    package
        .root()
        .get("model")
        .and_then(Value::as_mapping)
        .cloned()
        .unwrap_or_default()
}

fn asset_section(package: &RawDocumentPackage) -> Value {
    package
        .root()
        .get("model")
        .and_then(|model| model.get("materials"))
        .filter(|section| !section.is_null())
        .cloned()
        .unwrap_or(Value::Mapping(Mapping::new()))
}
fn asset_error(cause: impl std::fmt::Display) -> PackageCodecError {
    PackageCodecError(format!("document assets: {cause}"))
}

fn updated_asset_section(
    package: &RawDocumentPackage,
    before: &DocumentAssets,
    after: &DocumentAssets,
    recipe: &AssetRecipe,
) -> Result<Value, PackageCodecError> {
    let prior = AssetRecipe::capture(before).map_err(asset_error)?;
    let known = serde_yaml_ng::to_value(prior).map_err(asset_error)?;
    let original = asset_section(package);
    if after.is_empty() {
        return Ok(merge::merge_known_values(
            &original,
            &known,
            &Value::Mapping(Mapping::new()),
        ));
    }
    let replacement = serde_yaml_ng::to_value(recipe).map_err(asset_error)?;
    Ok(merge::merge_asset_recipe(&original, &known, &replacement))
}

fn contains_legacy_appearances(package: &RawDocumentPackage) -> bool {
    asset_section(package)
        .get("appearances")
        .and_then(Value::as_sequence)
        .is_some_and(|records| records.iter().any(|record| record.get("albedo").is_some()))
}
